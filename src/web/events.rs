use super::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Event, KeyboardEvent, WheelEvent};

type Shared = Rc<RefCell<App>>;
fn dialog(title: &str, body: &str) {
    set(
        "popup",
        &format!(
            "<div class='backdrop'><div role='dialog'><div class='dialog-title'>{title}<div class='spacer'></div>{}</div>{body}</div></div>",
            btn("dismiss", "close", "Close")
        ),
    );
    if get("query").is_some() {
        let _ = input("query").focus();
    }
}
fn item(action: &str, key: &str, title: &str) -> String {
    format!(
        "<button class='item' data-a='{}'>{} {}</button>",
        esc(action),
        icon(key),
        esc(title)
    )
}
fn download(path: &str, data: &[u8]) {
    if !crate::browser::download(path, data) {
        notify("Download failed.");
    }
}
use crate::browser::valid_path;
async fn import(app: Shared, files: web_sys::FileList, folder: bool) -> Result<(), JsValue> {
    let Project {
        name,
        files: loaded,
    } = crate::browser::read_files(files, folder).await?;
    if loaded.is_empty() {
        notify("No .bl files or blkit.toml found.");
        return Ok(());
    }

    let mut a = app.borrow_mut();
    if folder {
        if !window().confirm_with_message(
            "Replace the current workspace? Download a ZIP first to keep your existing project."
        ).unwrap_or(false) {return Ok(());}
        *a = App::new(Project {
            name,
            files: loaded,
        });
        if a.idx.processes.is_empty() {
            let first = a
                .state
                .project
                .files
                .iter()
                .position(|f| blocks(0, &f.text).iter().any(|b| b.kind == "process"))
                .unwrap_or(0);
            a.switch(first);
        }
    } else {
        let active = a.state.project.files.len();
        if loaded
            .iter()
            .any(|f| a.state.project.files.iter().any(|old| old.path == f.path))
        {
            notify("A file with this path is already open.");
            return Ok(());
        }
        a.checkpoint();
        a.state.project.files.extend(loaded);
        a.switch(active);
    }
    a.persist();
    a.render();
    Ok(())
}
impl App {
    fn search(&self, q: &str, only_processes: bool) {
        let mut results = String::new();
        for (i, f) in self.state.project.files.iter().enumerate() {
            if !only_processes && f.path.to_lowercase().contains(q) {
                results += &item(&format!("file:{i}"), "file", &f.path);
            }
            let mut p = 0;
            for b in blocks(i, &f.text) {
                if b.name.to_lowercase().contains(q) {
                    let title = format!("{}   ·   {}", b.name, basename(&f.path));
                    if b.kind == "process" {
                        results += &item(&format!("jump:{i}:{p}"), "diagram", &title);
                    } else if !only_processes {
                        results += &item(
                            &format!("goto:{i}:{}", b.span.start),
                            kind_icon(&b.kind),
                            &title,
                        );
                    }
                }
                if b.kind == "process" {
                    p += 1;
                }
            }
        }
        set(
            "results",
            if results.is_empty() {
                "<p>No matches</p>"
            } else {
                &results
            },
        );
    }
    fn change(&mut self, action: &str, new: &str) {
        self.checkpoint();
        let mut parts = action.split(':');
        match parts.next().unwrap() {
            "rename" => {
                if let Some(b) = self.node().cloned() {
                    match self.state.project.rename(&b, new) {
                        Ok(()) => {
                            if let Some(p) = self.positions.remove(&b.name) {
                                self.positions.insert(new.into(), p);
                            }
                            self.state.selected = new.into();
                        }
                        Err(e) => {
                            self.undo.pop();
                            notify(&e);
                        }
                    }
                }
            }
            "edit" => {
                if let Some(b) = self.node() {
                    let file = b.file;
                    let (start, end): (usize, usize) = (
                        parts.next().unwrap().parse().unwrap(),
                        parts.next().unwrap().parse().unwrap(),
                    );
                    self.state.project.files[file]
                        .text
                        .replace_range(start..end, new);
                }
            }
            "suffix" => {
                if let Some(e) = self.route() {
                    let range = e.target.end..e.span.end - 1;
                    self.text().replace_range(
                        range,
                        &if new.is_empty() {
                            String::new()
                        } else {
                            format!(" {new}")
                        },
                    );
                }
            }
            _ => {}
        }
        self.refresh();
        self.persist();
        // Keep toolbar targets alive when blur commits a property on mouse down.
        self.refresh_views();
        set("outline", &self.outline());
        set("inspect", &self.properties());
    }
    fn click_node(&mut self, id: String) {
        if self.connecting {
            if self.state.selected.is_empty() {
                self.select(id);
                notify("Select the target node.");
            } else if self.state.selected != id
                && let Some(p) = self.process()
            {
                let at = p.body.end;
                let from = &self.state.selected;
                let text = format!("  flow {from} -> {id};\n");
                self.checkpoint();
                self.text().insert_str(at, &text);
                self.connecting = false;
                self.refresh();
                self.persist();
                self.select(id);
            }
        } else {
            self.select(id);
        }
        self.render();
    }
    fn action(&mut self, a: &str) {
        set("popup", "");
        let (cmd, arg) = a.split_once(':').unwrap_or((a, ""));
        let n = || arg.parse::<usize>().unwrap();
        let pair = || {
            let (i, j) = arg.split_once(':').unwrap();
            (i.parse::<usize>().unwrap(), j.parse::<usize>().unwrap())
        };
        match cmd {
            "dismiss" => return,
            "left" => self.left = !self.left,
            "right" => self.right = !self.right,
            "folder" => {
                if !self.collapsed.remove(arg) {
                    self.collapsed.insert(arg.into());
                }
            }
            "file" => self.switch(n()),
            "close" => {
                if self.tabs.len() == 1 {
                    notify("The last editor stays open. Open another file to switch.");
                    return;
                }
                self.tabs.retain(|i| *i != n());
                if self.state.active == n() {
                    self.switch(*self.tabs.last().unwrap());
                }
            }
            "node" => return self.click_node(arg.into()),
            "edge" => {
                self.edge = Some(n());
                self.state.selected.clear();
                self.right = true;
            }
            "process" | "jump" => {
                let i = if cmd == "jump" {
                    let (f, i) = pair();
                    self.switch(f);
                    i
                } else {
                    n()
                };
                self.state.process = i;
                self.select(String::new());
                self.reset_view();
                self.refresh();
                self.mode = Mode::Split;
            }
            "goto" => {
                let (f, at) = pair();
                if self.state.active != f {
                    self.switch(f);
                }
                if self.mode == Mode::Diagram {
                    self.mode = Mode::Split;
                }
                self.problems = false;
                self.render();
                self.scroll_to(at, true);
                self.select_at_cursor();
                return;
            }
            "validate" => {
                self.refresh();
                if self.errors.is_empty() {
                    notify("BLKit validation passed");
                    return;
                } else {
                    self.problems = true;
                    if self.mode == Mode::Diagram {
                        self.mode = Mode::Split;
                    }
                }
            }
            "save" => {
                download(&self.file().path, self.file().text.as_bytes());
                return;
            }
            "zip" => {
                match self.state.project.archive() {
                    Ok(bytes) => download(&format!("{}.zip", self.state.project.name), &bytes),
                    Err(e) => notify(&e.to_string()),
                }
                return;
            }
            "open" | "folder-open" => {
                let picker = input(if cmd == "open" { "open" } else { "folder" });
                picker.set_value("");
                picker.click();
                return;
            }
            "download" => {
                return dialog(
                    "Export",
                    &[
                        item("save", "save", "Download current file"),
                        item("zip", "download", "Download project (.zip)"),
                    ]
                    .concat(),
                );
            }
            "project" => {
                return dialog(
                    "Workspace",
                    &[
                        item("folder-open", "open", "Open project folder"),
                        item("open", "file", "Add files to workspace"),
                        item("new", "new", "New BL file"),
                        item("zip", "download", "Download project (.zip)"),
                        item("example", "diagram", "Restore example project"),
                    ]
                    .concat(),
                );
            }
            "example" => {
                if window()
                    .confirm_with_message(
                        "Replace the workspace with the example? Export first to keep your work.",
                    )
                    .unwrap_or(false)
                {
                    *self = Self::new(Project::example());
                    self.persist();
                }
            }
            "new" => {
                if let Ok(Some(path)) = window()
                    .prompt_with_message_and_default("New file path", "processes/workflow.bl")
                {
                    if !valid_path(&path)
                        || !path.ends_with(".bl")
                        || self.state.project.files.iter().any(|f| f.path == path)
                    {
                        notify("Choose a unique .bl file path.");
                        return;
                    }
                    let id = basename(&path).trim_end_matches(".bl").replace('-', "_");
                    if !identifier(&id) {
                        notify("Use a valid BL identifier for the filename.");
                        return;
                    }
                    self.checkpoint();
                    let text = format!(
                        "namespace {id};\nversion \"1.0\";\n\nstart_event start {{}}\nend_event done {{}}\n\nprocess {id} {{\n  flow start -> done;\n}}\n"
                    );
                    self.state.project.files.push(File { path, text });
                    self.switch(self.state.project.files.len() - 1);
                    self.persist();
                }
            }
            "processes" | "search" => {
                dialog(
                    if cmd == "search" {
                        "Go to file or symbol"
                    } else {
                        "Processes"
                    },
                    if cmd == "search" {
                        r#"<input id="query" placeholder="Type to search…" autocomplete="off"><div id="results"></div>"#
                    } else {
                        "<div id='results'></div>"
                    },
                );
                self.search("", cmd == "processes");
                return;
            }
            "settings" => {
                return dialog(
                    "View settings",
                    &[
                        item("left", "left", "Toggle explorer"),
                        item("right", "right", "Toggle properties"),
                        item("panel", "bottom", "Toggle source panel"),
                        item("layout", "layout", "Reset diagram layout"),
                    ]
                    .concat(),
                );
            }
            "help" => {
                return dialog(
                    "BL Studio",
                    "<p>Open a BLKit project from the workspace menu. Projects stay in this browser. Save downloads the active file. Use the arrow beside Save to export the project.</p><p>Drag nodes to arrange them. Select a flow and press + to insert a step. Connect nodes with the bent arrow tool. Edit IDs, expressions and route conditions in Properties. Edit other declarations directly in Source.</p><p>Ctrl P   ·   Find files and symbols<br>Ctrl S   ·   Download file<br>Ctrl Z   ·   Undo<br>Ctrl Shift Z   ·   Redo<br>Esc   ·   Cancel tool</p>",
                );
            }
            "panel" => {
                self.mode = if self.mode == Mode::Diagram {
                    Mode::Split
                } else {
                    Mode::Diagram
                }
            }
            "diagram" => {
                self.mode = if self.mode == Mode::Diagram {
                    Mode::Split
                } else {
                    Mode::Diagram
                }
            }
            "source" | "problems" => {
                self.problems = cmd == "problems";
                if self.mode == Mode::Diagram {
                    self.mode = Mode::Split;
                }
            }
            "maximize" => {
                self.mode = if self.mode == Mode::Source {
                    Mode::Split
                } else {
                    Mode::Source
                }
            }
            "hide" => self.mode = Mode::Diagram,
            "undo" | "redo" => self.history(cmd == "redo"),
            "hand" | "pointer" | "connect" => {
                self.hand = cmd == "hand";
                self.connecting = cmd == "connect" && !self.connecting;
                if self.connecting {
                    notify(if self.state.selected.is_empty() {
                        "Select a source, then a target."
                    } else {
                        "Select the target node."
                    });
                }
            }
            "layout" => self.reset_view(),
            "fit" => {
                self.zoom = 1.;
                self.pan = Point::default();
            }
            "plus" | "minus" | "zoom-reset" => {
                self.zoom = match cmd {
                    "plus" => self.zoom + 0.1,
                    "minus" => self.zoom - 0.1,
                    _ => 1.,
                }
                .clamp(0.25, 3.);
                self.draw();
                return;
            }
            "remove-edge" => {
                if let Some(e) = self.route() {
                    let r = e.span.clone();
                    self.checkpoint();
                    self.text().replace_range(r, "");
                    self.edge = None;
                    self.refresh();
                    self.persist();
                }
            }
            "add" => {
                if self.idx.edges.is_empty() {
                    notify("Create a flow in Source first.");
                    return;
                }
                let mut items = String::new();
                for (i, e) in self.idx.edges.iter().enumerate() {
                    if self.edge.is_some_and(|j| j != i) {
                        continue;
                    }
                    if self.edge.is_none()
                        && self.idx.edges.iter().any(|e| e.from == self.state.selected)
                        && e.from != self.state.selected
                    {
                        continue;
                    }
                    items += &format!("<p>{} → {}</p>", label(&e.from), label(&e.to));
                    for (k, t) in [
                        ("input_request", "Input request"),
                        ("pause_for", "Pause"),
                        ("decision_task", "Decision task"),
                        ("xor_split", "Exclusive gateway"),
                    ] {
                        items += &item(&format!("insert:{i}:{k}"), kind_icon(k), t);
                    }
                }
                return dialog("Insert on flow", &items);
            }
            "insert" => {
                let (i, k) = arg.split_once(':').unwrap();
                let mut id = k.to_string();
                let mut suffix = 1;
                while self.idx.node(&id).is_some() {
                    id = format!("{k}_{suffix}");
                    suffix += 1;
                }
                let p = self.process().unwrap().clone();
                let edge = self.idx.edges[i.parse::<usize>().unwrap()].clone();
                self.checkpoint();
                insert_node(self.text(), &p, &edge, k, &id);
                self.select(id);
                self.refresh();
                self.persist();
                self.reset_view();
                if !self.errors.is_empty() {
                    notify("Complete the new node’s bindings or routes in Source.");
                }
            }
            _ => return,
        }
        self.render();
    }
}
fn target(e: &Event) -> Option<Element> {
    e.target()?.dyn_into().ok()
}
fn handle(app: &Shared, e: Event) {
    let Some(t) = target(&e) else {
        return;
    };
    let Ok(mut a) = app.try_borrow_mut() else {
        return;
    };
    match e.type_().as_str() {
        "input" => match t.id().as_str() {
            "editor" => a.update_source(),
            "query" => a.search(&input("query").value().to_lowercase(), false),
            _ => {}
        },
        "change" => {
            if let Some(field) = t.get_attribute("data-field") {
                let value = js_sys::Reflect::get(&t, &"value".into())
                    .unwrap()
                    .as_string()
                    .unwrap();
                a.change(&field, &value);
            } else if matches!(t.id().as_str(), "open" | "folder")
                && let Some(files) = input(&t.id()).files()
            {
                let app = app.clone();
                spawn_local(async move {
                    if import(app, files, t.id() == "folder").await.is_err() {
                        notify("Could not read those files.");
                    }
                });
            }
        }
        "click" => {
            if let Ok(Some(b)) = t.closest("[data-a]") {
                a.action(&b.get_attribute("data-a").unwrap());
            } else if t.class_name() == "backdrop" {
                set("popup", "");
            } else if t.id() == "editor" {
                a.sync_scroll();
                a.select_at_cursor();
                a.typing = false;
            }
        }
        "mousedown" => {
            let m = e.unchecked_ref::<MouseEvent>();
            if m.button() == 0
                && (t.id() == "resize"
                    || t.closest("#graph").unwrap().is_some()
                        && t.closest("[data-a]").unwrap().is_none())
            {
                a.start_drag(m, &t);
            }
        }
        "mousemove" => a.moving(e.unchecked_ref()),
        "mouseup" => {
            if let Some(d) = a.drag.take()
                && !d.id.starts_with('@')
            {
                a.click_node(d.id);
            }
        }
        "wheel" => {
            if t.closest("#graph").unwrap().is_some() {
                let w = e.unchecked_ref::<WheelEvent>();
                e.prevent_default();
                a.zoom = (a.zoom - w.delta_y().signum() * 0.1).clamp(0.25, 3.);
                a.draw();
            }
        }
        "keydown" => {
            let k = e.unchecked_ref::<KeyboardEvent>();
            let key = k.key().to_lowercase();
            if key == "escape" {
                a.action("pointer");
                set("popup", "");
                return;
            }
            if key == "enter" && t.id() == "query" {
                if let Some(first) = el("results").first_element_child()
                    && let Some(action) = first.get_attribute("data-a")
                {
                    a.action(&action);
                }
                return;
            }
            if key == "enter"
                && t.has_attribute("data-field")
                && (!t.is_instance_of::<HtmlTextAreaElement>() || k.ctrl_key() || k.meta_key())
            {
                e.prevent_default();
                drop(a);
                let _ = t.unchecked_into::<web_sys::HtmlElement>().blur();
                return;
            }
            if k.ctrl_key() || k.meta_key() {
                let action = match key.as_str() {
                    "s" => "save",
                    "p" => "search",
                    "z" | "y" if t.has_attribute("data-field") => return,
                    "z" if !k.shift_key() => "undo",
                    "y" | "z" => "redo",
                    _ => return,
                };
                e.prevent_default();
                if t.has_attribute("data-field") {
                    drop(a);
                    let _ = t.unchecked_into::<web_sys::HtmlElement>().blur();
                    app.borrow_mut().action(action);
                } else {
                    a.action(action);
                }
            } else if key == "tab" && t.id() == "editor" {
                e.prevent_default();
                let ed = editor();
                let next = ed.selection_start().ok().flatten().unwrap_or(0) + 2;
                let _ = ed.set_range_text("  ");
                let _ = ed.set_selection_range(next, next);
                a.update_source();
            }
        }
        "keyup" if t.id() == "editor" => {
            a.sync_scroll();
            let key = e.unchecked_ref::<KeyboardEvent>().key();
            if key.starts_with("Arrow")
                || matches!(key.as_str(), "Home" | "End" | "PageDown" | "PageUp")
            {
                a.typing = false;
                a.select_at_cursor();
            }
        }
        "scroll" if t.id() == "editor" => a.sync_scroll(),
        _ => {}
    }
}
pub fn listen(app: Shared) {
    for name in [
        "input",
        "change",
        "click",
        "mousedown",
        "mousemove",
        "mouseup",
        "wheel",
        "keydown",
        "keyup",
        "scroll",
    ] {
        let app = app.clone();
        let callback = Closure::<dyn FnMut(Event)>::new(move |e| handle(&app, e));
        document()
            .add_event_listener_with_callback_and_bool(
                name,
                callback.as_ref().unchecked_ref(),
                name == "scroll",
            )
            .unwrap();
        callback.forget();
    }
    let cb = Closure::<dyn FnMut()>::new(move || app.borrow_mut().draw());
    window().set_onresize(Some(cb.as_ref().unchecked_ref()));
    cb.forget();
}
