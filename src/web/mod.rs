mod canvas;
mod events;
mod icons;
mod view;
use crate::{graph::*, model::*};
use icons::*;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Element, HtmlInputElement, HtmlTextAreaElement, MouseEvent};

fn window() -> web_sys::Window {
    web_sys::window().unwrap()
}
fn document() -> web_sys::Document {
    window().document().unwrap()
}
fn get(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}
fn el(id: &str) -> Element {
    get(id).unwrap()
}
fn set(id: &str, html: &str) {
    if let Some(e) = get(id) {
        e.set_inner_html(html);
    }
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn label(id: &str) -> String {
    let mut name = id.replace('_', " ");
    if let Some(c) = name.get_mut(..1) {
        c.make_ascii_uppercase();
    }
    esc(&name)
}
fn btn(action: &str, key: &str, title: &str) -> String {
    format!(
        r#"<button data-a="{action}" title="{title}" aria-label="{title}">{}</button>"#,
        icon(key)
    )
}
fn notify(message: &str) {
    let toast = el("toast");
    toast.set_text_content(Some(message));
    toast.set_class_name("");
    let _ = toast.client_width();
    toast.set_class_name("show");
}
fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
fn input(id: &str) -> HtmlInputElement {
    el(id).unchecked_into()
}
fn editor() -> HtmlTextAreaElement {
    el("editor").unchecked_into()
}

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Diagram,
    Split,
    Source,
}
struct Drag {
    id: String,
    start: Point,
    initial: Point,
}
#[derive(Clone)]
struct Snapshot {
    project: Project,
    active: usize,
    process: usize,
    selected: String,
}
struct App {
    state: Snapshot,
    idx: Index,
    tabs: Vec<usize>,
    errors: Vec<(usize, String)>,
    collapsed: HashSet<String>,
    left: bool,
    right: bool,
    mode: Mode,
    problems: bool,
    hand: bool,
    connecting: bool,
    pan: Point,
    zoom: f64,
    scale: f64,
    positions: HashMap<String, Point>,
    drag: Option<Drag>,
    edge: Option<usize>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    typing: bool,
    dirty: bool,
    panel_height: i32,
}
impl App {
    fn new(project: Project) -> Self {
        let idx = project.index(0, 0);
        let selected = idx
            .nodes
            .iter()
            .find(|n| n.kind == "decision_task")
            .or(idx.nodes.first())
            .map(|b| b.name.clone())
            .unwrap_or_default();
        let errors = project.problems();
        let mut tabs = vec![0];
        if let Some(i) = project
            .files
            .iter()
            .position(|f| f.path == "decisions/pricing.bl")
        {
            tabs.push(i);
        }
        let width = window().inner_width().unwrap().as_f64().unwrap_or(1200.);
        Self {
            state: Snapshot {
                project,
                active: 0,
                process: 0,
                selected,
            },
            idx,
            tabs,
            errors,
            left: width > 940.,
            right: width > 720.,
            mode: Mode::Split,
            problems: false,
            hand: false,
            connecting: false,
            pan: Point::default(),
            zoom: 1.,
            scale: 1.,
            positions: HashMap::new(),
            collapsed: HashSet::new(),
            drag: None,
            edge: None,
            undo: vec![],
            redo: vec![],
            typing: false,
            dirty: false,
            panel_height: 0,
        }
    }
    fn file(&self) -> &File {
        &self.state.project.files[self.state.active]
    }
    fn text(&mut self) -> &mut String {
        &mut self.state.project.files[self.state.active].text
    }
    fn node(&self) -> Option<&Block> {
        self.idx.node(&self.state.selected)
    }
    fn process(&self) -> Option<&Block> {
        self.idx.processes.get(self.state.process)
    }
    fn route(&self) -> Option<&Edge> {
        self.edge.and_then(|i| self.idx.edges.get(i))
    }
    fn refresh(&mut self) {
        self.idx = self
            .state
            .project
            .index(self.state.active, self.state.process);
        if self.state.process >= self.idx.processes.len() && self.state.process > 0 {
            self.state.process = 0;
            self.idx = self.state.project.index(self.state.active, 0);
        }
        self.errors = self.state.project.problems();
    }
    fn persist(&mut self) {
        if crate::browser::persist(&self.state.project) {
            return;
        }
        self.dirty = false;
        notify("Browser storage unavailable. Download your work before leaving.");
    }
    fn checkpoint(&mut self) {
        if self.undo.len() >= 80 {
            self.undo.remove(0);
        }
        self.undo.push(self.state.clone());
        self.redo.clear();
        self.dirty = true;
        self.typing = false;
    }
    fn history(&mut self, forward: bool) {
        let (src, dest) = if forward {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(s) = src.pop() {
            dest.push(std::mem::replace(&mut self.state, s));
            self.tabs.retain(|i| *i < self.state.project.files.len());
            if !self.tabs.contains(&self.state.active) {
                self.tabs.push(self.state.active);
            }
            self.edge = None;
            self.dirty = true;
            self.refresh();
            self.persist();
        }
    }
    fn switch(&mut self, i: usize) {
        if !self.tabs.contains(&i) {
            self.tabs.push(i);
        }
        self.state.active = i;
        self.state.process = 0;
        self.state.selected.clear();
        self.edge = None;
        self.problems = false;
        self.connecting = false;
        self.reset_view();
        self.refresh();
        self.mode = if self.idx.processes.is_empty() {
            Mode::Source
        } else {
            Mode::Split
        };
    }
    fn reset_view(&mut self) {
        self.pan = Point::default();
        self.zoom = 1.;
        self.positions.clear();
    }
    fn select(&mut self, id: String) {
        self.state.selected = id;
        self.edge = None;
        self.problems = false;
    }
}
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&info.to_string().into())
    }));
    let project = crate::browser::load();
    let mut app = App::new(project);
    app.render();
    events::listen(Rc::new(RefCell::new(app)));
}
