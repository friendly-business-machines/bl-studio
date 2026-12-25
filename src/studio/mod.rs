mod actions;
use actions::Cmd;
mod chat;
mod control;
mod groups;
mod jobs;
mod search;
mod sim;
use crate::revision::Revision;
mod diagram;
mod menu;
use crate::tabs::{Direction, Layout, Tab, Tabs};
use menu::TopMenu;
mod syntax;
mod view;

#[cfg(target_arch = "wasm32")]
use crate::browser as platform;
#[cfg(feature = "desktop")]
use crate::native as platform;
use crate::{
    agent::Proposal,
    graph::insert_node,
    model::{Block, File, Index, Project, blocks, identifier, tokens},
    protocol::*,
};
use chat::Chat;
use gpui_kit::{
    assets::IconName as I,
    component::{
        input::{Editor, EditorState, Input, InputEvent, InputState, TabSize},
        theme::{Theme, ThemeMode},
    },
    prelude::*,
    *,
};
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
};
use view::{base, *};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, prelude::*};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::JsFuture;

gpui_kit::assets::icon_assets!(
    StudioAssets,
    [
        Search,
        Check,
        ChevronDown,
        ChevronRight,
        ChevronUp,
        ChevronLeft,
        CircleCheck,
        CircleAlert,
        X,
        Close,
        Play,
        Plus,
        Minus,
        Folder,
        FolderOpen,
        FilePlus,
        FileText,
        Files,
        Save,
        Download,
        Send,
        ArrowUp,
        MessageSquare,
        MessagesSquare,
        Bot,
        User,
        Table,
        Workflow,
        Network,
        Diamond,
        LayoutDashboard,
        MousePointer2,
        Hand,
        Undo2,
        Redo2,
        Maximize,
        Minimize,
        Columns2,
        Rows2,
        PanelLeft,
        PanelRight,
        PanelBottom,
        Code,
        Settings2,
        GitBranch,
        ArrowRight,
        ArrowLeft,
        Clock,
        Square,
        Circle,
        Link,
        CircleQuestionMark,
        CaseSensitive,
        WholeWord,
        Regex,
        Replace,
        ReplaceAll,
        ArrowDown,
        Ellipsis,
        LoaderCircle
    ]
);

#[cfg(target_arch = "wasm32")]
thread_local! {
    static HANDLE:RefCell<Option<ApplicationHandle>>=const{RefCell::new(None)};
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() {
    gpui_kit::platform::web_init();
    let app = gpui_kit::platform::single_threaded_web().with_assets(StudioAssets);
    let handle = app.run_embedded(initialize);
    HANDLE.with(|h| *h.borrow_mut() = Some(handle));
}

#[cfg(feature = "desktop")]
pub fn start_desktop() {
    gpui_kit::application().with_assets(StudioAssets).run(|cx| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        initialize(cx);
    });
}

fn initialize(cx: &mut App) {
    gpui_kit::init(cx);
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("fonts/Inter-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("fonts/JetBrainsMono-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("fonts/IBMPlexSans-Regular.ttf").as_slice()),
        ])
        .expect("Bundled fonts");
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |t| {
        t.font_family = "Inter Variable".into();
        t.mono_font_family = "JetBrains Mono".into();
        t.mono_font_size = px(13.);
    });
    let options = WindowOptions {
        app_id: Some("io.github.friendly_business_machines.BlStudio".into()),
        ..Default::default()
    };
    gpui_kit::open_window(options, cx, |window, cx| {
        let studio = cx.new(|cx| Studio::new(window, cx));
        #[cfg(feature = "desktop")]
        {
            window.set_window_title("BL Studio");
            let weak = studio.downgrade();
            window.on_window_should_close(cx, move |_, cx| {
                let Some(entity) = weak.upgrade() else {
                    return true;
                };
                let s = entity.read(cx);
                !s.project.files.iter().any(|file| s.git.dirty(file))
                    || platform::confirm("Close BL Studio and discard unsaved changes?")
            });
        }
        studio
    })
    .detach_and_log_err(cx);
    cx.activate(true);
}

#[derive(Clone)]
struct Snapshot {
    group: usize,
    project: Project,
    active: usize,
    process: usize,
    selected: String,
}
#[derive(Clone, Copy, PartialEq)]
enum Popup {
    Bar(TopMenu),
    Export,
    Projects,
    #[cfg(feature = "desktop")]
    Name(bool),
    Revision,
    Search,
    Insert,
    Processes,
    Providers,

    Review,
    Diff,
    Help,
    #[cfg(feature = "desktop")]
    Tools,
}
#[derive(Clone, Copy, PartialEq)]
enum Pane {
    Split,
    Diagram,
    Source,
}

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Agents,
    Search,
    Explorer,
    Control,
    Jobs,
}
struct Group {
    sim: Option<sim::Panel>,
    id: usize,
    active: usize,
    process: usize,
    selected: String,
    idx: Index,
    tabs: Tabs,
    tab_scroll: ScrollHandle,
    edge: Option<usize>,
    editor: Entity<EditorState>,
    pane: Pane,
    problems: bool,
    zoom: f32,
    pan: Point<Pixels>,
    positions: HashMap<String, Point<Pixels>>,
    hand: bool,
    connecting: bool,
    bottom: f32,
}
struct Studio {
    project: Project,
    group: Group,
    others: HashMap<usize, Group>,
    layout: Layout,
    next_group: usize,
    drop_target: Option<(usize, Option<Direction>)>,
    errors: Vec<(usize, String)>,
    menu_row: Option<usize>,
    section: Section,
    #[cfg(feature = "desktop")]
    tools: platform::Tools,
    jobs: jobs::Jobs,
    git: control::Git,
    commit: Entity<InputState>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    typing: bool,
    focus: FocusHandle,
    ident: Entity<InputState>,
    logic: Entity<InputState>,
    query: Entity<InputState>,
    find: Entity<InputState>,
    chats: Vec<Chat>,
    pending: Option<usize>,
    generation: u64,
    popup: Option<Popup>,
    message: String,
    left: bool,
    right: bool,
    split_right: bool,
    collapsed: HashSet<String>,
    drag: Option<diagram::Drag>,
}
impl Studio {
    fn new_group(id: usize, file: usize, window: &mut Window, cx: &mut Context<Self>) -> Group {
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("bl")
                .line_number(true)
                .indent_guides(true)
                .folding(true)
                .soft_wrap(false)
                .tab_size(TabSize {
                    tab_size: 2,
                    hard_tabs: false,
                })
        });
        editor.update(cx, |ed, cx| {
            ed.set_highlighter_factory(Rc::new(|_| Some(Box::<syntax::BlSyntax>::default())), cx)
        });
        cx.subscribe_in(
            &editor,
            window,
            |this, ed, event: &InputEvent, window, cx| {
                // Replacing the text of another visible editor can emit Change as well.
                if *ed != this.group.editor {
                    return;
                }
                if matches!(event, InputEvent::Change) {
                    let text = ed.read(cx).value().to_string();
                    if text == this.file().text {
                        return;
                    }
                    if !this.typing {
                        this.checkpoint();
                        this.typing = true;
                    }
                    *this.text() = text;
                    this.refresh(window, cx, true);
                } else if matches!(event, InputEvent::Blur) {
                    this.typing = false;
                }
            },
        )
        .detach();

        Group {
            sim: None,
            id,
            active: file,
            process: 0,
            selected: String::new(),
            idx: Index::default(),
            tabs: Tabs::new(file),
            tab_scroll: ScrollHandle::new(),
            edge: None,
            editor,
            pane: Pane::Split,
            problems: false,
            zoom: 1.,
            pan: Point::default(),
            positions: HashMap::new(),
            hand: false,
            connecting: false,
            bottom: 0.,
        }
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let project = Project::example();
        let group = Self::new_group(0, 0, window, cx);
        let ident = cx.new(|cx| InputState::new(window, cx));
        let logic = cx.new(|cx| InputState::new(window, cx));
        let find = cx.new(|cx| InputState::new(window, cx).placeholder("Search project…"));
        cx.subscribe_in(&find, window, |this, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && let Some(cmd) = this.first_match(cx)
            {
                this.run(cmd, w, cx);
            }
            cx.notify();
        })
        .detach();
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Find files and symbols…"));
        for (field, is_id) in [(&ident, true), (&logic, false)] {
            cx.subscribe_in(
                field,
                window,
                move |this, input, event: &InputEvent, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        this.commit_field(is_id, input.read(cx).value().to_string(), w, cx);
                    }
                },
            )
            .detach();
        }
        cx.subscribe_in(&query, window, |this, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                #[cfg(feature = "desktop")]
                if let Some(Popup::Name(project)) = this.popup {
                    this.run(
                        if project {
                            Cmd::CreateProject
                        } else {
                            Cmd::New
                        },
                        w,
                        cx,
                    );
                    return;
                }
                if let Some((_, _, cmd)) = this.search(cx).into_iter().next() {
                    this.run(cmd, w, cx);
                }
            }
            cx.notify();
        })
        .detach();
        #[cfg(target_arch = "wasm32")]
        let width = platform::window()
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.);
        #[cfg(feature = "desktop")]
        let width = f32::from(window.viewport_size().width);
        let mut s = Self {
            project,
            group,
            others: HashMap::new(),
            layout: Layout::Leaf(0),
            next_group: 1,
            drop_target: None,
            errors: vec![],
            menu_row: None,
            section: Section::Explorer,
            #[cfg(feature = "desktop")]
            tools: platform::Tools::default(),
            jobs: jobs::Jobs::default(),
            git: control::Git::default(),
            commit: cx.new(|cx| InputState::new(window, cx).placeholder("Commit message")),
            undo: vec![],
            redo: vec![],
            typing: false,
            focus,
            ident,
            logic,
            query,
            find,
            chats: vec![],
            pending: None,
            generation: 0,
            popup: None,
            message: String::new(),
            left: width > 750.,
            right: width > 1100.,
            split_right: false,
            collapsed: HashSet::new(),
            drag: None,
        };
        s.git_action(GitAction::Open(String::new()), window, cx);
        s
    }
    fn file(&self) -> &File {
        &self.project.files[self.group.active]
    }
    fn text(&mut self) -> &mut String {
        &mut self.project.files[self.group.active].text
    }
    fn node(&self) -> Option<&Block> {
        self.group.idx.node(&self.group.selected)
    }
    fn open_project(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.generation += 1;
        self.chats.clear();
        self.find.update(cx, |s, cx| s.set_value("", w, cx));
        self.git = control::Git::default();
        self.section = Section::Explorer;
        self.jobs = jobs::Jobs::default();
        self.commit.update(cx, |c, cx| c.set_value("", w, cx));
        self.pending = None;
        self.undo.clear();
        self.redo.clear();
        self.collapsed.clear();
        let files = &self.project.files;
        let first = files
            .iter()
            .position(|f| f.path == "processes/order_approval.bl")
            .or_else(|| {
                files
                    .iter()
                    .position(|f| blocks(0, &f.text).iter().any(|b| b.kind == "process"))
            })
            .unwrap_or(0);
        self.others.clear();
        self.layout = Layout::Leaf(self.group.id);
        self.drop_target = None;
        self.group.tabs = Tabs::new(first);
        if let Some(i) = files.iter().position(|f| f.path == "decisions/pricing.bl")
            && i != first
        {
            self.group.tabs.open.push(Tab::File(i));
        }
        self.switch(first, w, cx);
    }
    fn reset_layout(&mut self) {
        self.group.zoom = 1.;
        self.group.positions.clear();
        self.group.pan = Point::default();
        self.drag = None;
    }
    fn activate(&mut self, tab: Tab, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(tab, Tab::Chat(_))
            && let Some(other) = self.others.values().find(|g| g.tabs.open.contains(&tab))
        {
            self.focus_group(other.id, w, cx);
        }
        self.group
            .tab_scroll
            .scroll_to_item(self.group.tabs.activate(tab));
        self.drag = None;
        self.group.connecting = false;
        match tab {
            Tab::Chat(i) => self.chats[i].composer.update(cx, |s, cx| s.focus(w, cx)),
            Tab::File(i) if i != self.group.active => self.switch(i, w, cx),
            Tab::File(_) => self.focus.focus(w, cx),
        }
    }
    fn switch(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.group
            .tab_scroll
            .scroll_to_item(self.group.tabs.activate(Tab::File(i)));
        self.focus.focus(w, cx);
        self.group.sim = None;
        self.group.active = i;
        self.group.process = 0;
        self.group.selected.clear();
        self.group.problems = false;
        self.group.edge = None;
        self.group.connecting = false;
        self.typing = false;
        self.reset_layout();
        self.refresh(w, cx, false);
        self.group.pane = if self.group.idx.processes.is_empty() {
            Pane::Source
        } else {
            Pane::Split
        };
        self.select_first(w, cx);
    }
    fn select_first(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self
            .group
            .idx
            .nodes
            .iter()
            .filter(|b| {
                self.group.idx.edges.is_empty()
                    || self
                        .group
                        .idx
                        .edges
                        .iter()
                        .any(|e| e.from == b.name || e.to == b.name)
            })
            .min_by_key(|b| b.kind != "decision_task")
            .map(|b| b.name.clone())
            .unwrap_or_default();
        self.select(id, w, cx);
    }
    fn checkpoint(&mut self) {
        if self.undo.len() >= 60 {
            self.undo.remove(0);
        }
        self.undo.push(self.snapshot());
        self.redo.clear();
        self.typing = false;
    }
    fn refresh(&mut self, w: &mut Window, cx: &mut Context<Self>, changed: bool) {
        if changed {
            self.group.sim = None;
            for group in self.others.values_mut() {
                group.sim = None;
            }
        }
        self.group.sync(&self.project, false, w, cx);
        for group in self.others.values_mut() {
            group.sync(&self.project, true, w, cx);
        }
        self.errors = self.project.problems();
        if changed {
            self.message = if self.project.files.iter().any(|f| self.git.dirty(f)) {
                "Unsaved changes"
            } else {
                "Saved"
            }
            .into();
        }
        self.fields(w, cx);
        cx.notify();
    }
    fn select(&mut self, id: String, w: &mut Window, cx: &mut Context<Self>) {
        self.group.selected = id;
        self.group.edge = None;
        self.group.problems = false;
        self.fields(w, cx);
        if let Some(b) = self.node()
            && b.file == self.group.active
        {
            self.reveal(b.span.start, cx);
        }
        cx.notify();
    }
    fn reveal(&self, offset: usize, cx: &mut Context<Self>) {
        let line = self.file().text[..offset]
            .matches('\n')
            .count()
            .saturating_sub(1);
        self.group.editor.update(cx, |s, cx| {
            s.set_selected_range(offset..offset, cx);
            s.set_scroll_y_f64(-(line as f64) * 20., cx);
        });
    }
    fn editable(&self) -> Option<(usize, Range<usize>, &'static str)> {
        if let Some(e) = self.group.edge.and_then(|i| self.group.idx.edges.get(i)) {
            return Some((
                self.group.active,
                e.target.end..e.span.end - 1,
                "Route condition",
            ));
        }
        let b = self.node()?;
        let text = &self.project.files[b.file].text[b.body.clone()];
        let t = tokens(text);
        for (i, r) in t.iter().enumerate() {
            let title = match &text[r.clone()] {
                "expression" => "Literal expression",
                "prompt" => "Prompt",
                "duration" => "Duration",
                _ => continue,
            };
            let end = t[i + 1..].iter().find(|r| &text[(*r).clone()] == ";")?;
            return Some((
                b.file,
                b.body.start + t[i + 1].start..b.body.start + end.start,
                title,
            ));
        }
        None
    }
    fn fields(&self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.group.selected.clone();
        let logic = self
            .editable()
            .map(|(f, r, _)| self.project.files[f].text[r].trim().to_owned())
            .unwrap_or_default();
        for (state, value) in [(&self.ident, id), (&self.logic, logic)] {
            if state.read(cx).value().as_ref() != value {
                state.update(cx, |s, cx| s.set_value(value, w, cx));
            }
        }
    }
    fn commit_field(&mut self, id: bool, value: String, w: &mut Window, cx: &mut Context<Self>) {
        if id {
            let Some(b) = self.node().cloned() else {
                return;
            };
            if b.name == value {
                return;
            }
            let mut next = self.project.clone();
            if let Err(e) = next.rename(&b, &value) {
                self.message = e;
                self.fields(w, cx);
                cx.notify();
                return;
            }
            self.checkpoint();
            self.project = next;
            if let Some(offset) = self.group.positions.remove(&b.name) {
                self.group.positions.insert(value.clone(), offset);
            }
            self.group.selected = value;
        } else if let Some((f, r, _)) = self.editable() {
            if self.project.files[f].text[r.clone()].trim() == value.trim() {
                return;
            }
            self.checkpoint();
            let value = if self.group.edge.is_some() && !value.is_empty() {
                format!(" {}", value.trim())
            } else {
                value
            };
            self.project.files[f].text.replace_range(r, &value);
        } else {
            return;
        }
        self.refresh(w, cx, true);
        if let Some(b) = self.node()
            && b.file == self.group.active
        {
            self.reveal(b.span.start, cx);
        }
    }
}
