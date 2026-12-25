use super::*;
pub(super) const BG: u32 = 0x14151c;
pub(super) const PANEL: u32 = 0x1a1b23;
pub(super) const CONTROL: u32 = 0x23252f;
pub(super) const LINE: u32 = 0x333542;
pub(super) const FG: u32 = 0xe3e5f1;
pub(super) const MUTED: u32 = 0xa7acbf;
pub(super) const PURPLE: u32 = 0xb59cff;
pub(super) const BLUE: u32 = 0x7ebfff;
pub(super) const GREEN: u32 = 0x68dbb5;
pub(super) const RED: u32 = 0xff8492;
pub(super) const GOLD: u32 = 0xf6bb60;
pub(super) const ACCENT: u32 = 0x765de0;
pub(super) const SELECT: u32 = 0x362e50;
pub(super) fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
pub(super) fn label(id: &str) -> String {
    let mut name = id.replace('_', " ");
    if let Some(c) = name.get_mut(..1) {
        c.make_ascii_uppercase();
    }
    name
}
pub(super) fn kind(k: &str) -> (I, u32) {
    match k {
        "start_event" => (I::Circle, GREEN),
        "input_request" => (I::User, BLUE),
        "decision_task" => (I::Table, PURPLE),
        s if s.ends_with("_event") => (I::Circle, RED),
        s if s.ends_with("_join") || s.ends_with("_split") => (I::Diamond, GOLD),
        "pause_for" | "pause_until" => (I::Clock, BLUE),
        _ => (I::Workflow, BLUE),
    }
}
pub(super) fn row() -> Div {
    div().flex().items_center()
}
pub(super) fn col() -> Div {
    div().flex().flex_col()
}
pub(super) fn space() -> Div {
    div().flex_1()
}
pub(super) fn heading(s: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(0xbfc3d5))
        .child(s.into())
}
pub(super) fn ic(i: I, size: f32) -> Svg {
    svg()
        .path(i.path())
        .text_color(rgb(0xc4c7d7))
        .size(px(size))
        .flex_shrink_0()
}
pub(super) fn tap(
    cx: &mut Context<Studio>,
    id: impl Into<SharedString>,
    cmd: Cmd,
) -> Stateful<Div> {
    clickable(cx, id, cmd).hover(|s| s.bg(rgb(0x30313e)))
}
pub(super) fn clickable(
    cx: &mut Context<Studio>,
    id: impl Into<SharedString>,
    cmd: Cmd,
) -> Stateful<Div> {
    row()
        .id(id.into())
        .cursor_pointer()
        .on_click(cx.listener(move |s, _, w, cx| {
            cx.stop_propagation();
            s.run(cmd.clone(), w, cx);
        }))
}
pub(super) fn tool(
    cx: &mut Context<Studio>,
    id: impl Into<SharedString>,
    i: I,
    cmd: Cmd,
) -> Stateful<Div> {
    tap(cx, id, cmd)
        .rounded_md()
        .size(px(28.))
        .justify_center()
        .text_color(rgb(MUTED))
        .child(ic(i, 16.))
}
pub(super) fn primary(
    cx: &mut Context<Studio>,
    id: &'static str,
    cmd: Cmd,
    text: impl Into<SharedString>,
) -> Stateful<Div> {
    clickable(cx, id, cmd)
        .bg(rgb(ACCENT))
        .hover(|s| s.bg(rgb(0x876cf4)))
        .rounded_md()
        .px(px(11.))
        .h(px(30.))
        .child(text.into())
}
fn activity(
    cx: &mut Context<Studio>,
    name: &'static str,
    icon: I,
    cmd: Cmd,
    active: bool,
) -> Stateful<Div> {
    tool(cx, name, icon, cmd)
        .size(px(34.))
        .when(active, |d| d.bg(rgb(SELECT)))
        .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(name).build(w, cx))
}
fn bar() -> Div {
    row()
        .px(px(13.))
        .h(px(39.))
        .flex_shrink_0()
        .gap(px(7.))
        .border_b_1()
        .border_color(rgb(LINE))
}
fn badge(path: &str) -> Div {
    if path.ends_with(".bl") {
        div()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(PURPLE))
            .text_size(px(12.))
            .child("BL")
    } else {
        div().text_color(rgb(GOLD)).child(ic(I::Settings2, 15.))
    }
}
impl Studio {
    fn header(&self, width: f32, cx: &mut Context<Self>) -> Div {
        bar()
            .h(px(52.))
            .bg(rgb(PANEL))
            .gap(px(8.))
            .child(
                svg()
                    .data(include_bytes!("../../public/mark.svg"))
                    .size(px(27.))
                    .text_color(rgb(PURPLE)),
            )
            .when(width > 840., |d| {
                d.child(
                    div()
                        .w(px(76.))
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("BL Studio"),
                )
            })
            .child(self.menu_bar(cx))
            .child(space())
            .when(width > 965., |d| {
                d.child(
                    tap(cx, "search", Cmd::Menu(Popup::Search))
                        .w(px((width * 0.29).min(410.)))
                        .h(px(31.))
                        .bg(rgb(CONTROL))
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(LINE))
                        .px(px(11.))
                        .gap(px(8.))
                        .text_color(rgb(MUTED))
                        .text_size(px(12.))
                        .child(ic(I::Search, 15.))
                        .child("Search files and symbols")
                        .child(space())
                        .child("Ctrl P"),
                )
            })
            .child(space())
            .child(
                tap(cx, "validate", Cmd::Validate)
                    .gap(px(6.))
                    .p(px(7.))
                    .child(ic(I::Play, 15.).text_color(rgb(GREEN)))
                    .child("Validate"),
            )
            .child(
                row()
                    .bg(rgb(ACCENT))
                    .rounded_md()
                    .child(
                        tap(cx, "save", Cmd::Save)
                            .rounded_md()
                            .h(px(31.))
                            .px(px(12.))
                            .gap(px(7.))
                            .child(ic(I::Save, 16.))
                            .child("Save"),
                    )
                    .child(
                        tool(cx, "export", I::ChevronDown, Cmd::Menu(Popup::Export))
                            .text_color(rgb(0xffffff))
                            .border_l_1()
                            .border_color(rgb(0x9f89ff)),
                    ),
            )
    }
    fn sidebar(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let mut tree = col().flex_1().min_h_0().id("tree").overflow_y_scroll();
        let mut seen = HashSet::new();
        for (i, f) in self.project.files.iter().enumerate() {
            let mut path = String::new();
            let mut hidden = false;
            let mut indent = 15.;
            for segment in f.path.split('/').take(f.path.matches('/').count()) {
                path.push_str(segment);
                path.push('/');
                hidden = self.collapsed.contains(&path);
                if seen.insert(path.clone()) {
                    tree = tree.child(
                        tap(cx, format!("dir-{path}"), Cmd::Fold(path.clone()))
                            .flex_shrink_0()
                            .h(px(28.))
                            .pl(px(indent))
                            .gap(px(7.))
                            .child(ic(
                                if hidden {
                                    I::ChevronRight
                                } else {
                                    I::ChevronDown
                                },
                                13.,
                            ))
                            .child(
                                ic(if hidden { I::Folder } else { I::FolderOpen }, 16.)
                                    .text_color(rgb(MUTED)),
                            )
                            .child(segment.to_owned()),
                    );
                }
                if hidden {
                    break;
                }
                indent += 17.;
            }
            if !hidden {
                tree = tree.child(
                    tap(cx, format!("file-{i}"), Cmd::File(i))
                        .flex_shrink_0()
                        .h(px(28.))
                        .pl(px(indent + 20.))
                        .gap(px(8.))
                        .when(self.group.tabs.active == Tab::File(i), |d| {
                            d.bg(rgb(SELECT))
                        })
                        .child(badge(&f.path))
                        .child(div().truncate().child(base(&f.path).to_owned())),
                );
            }
        }
        let hidden = self.collapsed.contains("@tree");
        col()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                bar()
                    .child(heading("EXPLORER"))
                    .child(space())
                    .child(tool(cx, "new", I::FilePlus, Cmd::New))
                    .child(tool(cx, "open", I::FolderOpen, Cmd::Open(false))),
            )
            .child(
                tap(cx, "root", Cmd::Fold("@tree".into()))
                    .h(px(32.))
                    .flex_shrink_0()
                    .gap(px(6.))
                    .px(px(11.))
                    .child(ic(
                        if hidden {
                            I::ChevronRight
                        } else {
                            I::ChevronDown
                        },
                        14.,
                    ))
                    .child(heading(self.project.name.to_uppercase())),
            )
            .when(!hidden, |d| d.child(tree))
    }
    fn properties(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let section = |title: &'static str| {
            row()
                .h(px(38.))
                .gap(px(6.))
                .child(ic(I::ChevronDown, 13.))
                .child(title)
        };
        let shell = col()
            .w(px(width))
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_l_1()
            .border_color(rgb(LINE))
            .child(
                bar()
                    .child(heading("PROPERTIES"))
                    .child(space())
                    .child(tool(cx, "hide-props", I::X, Cmd::Right)),
            );
        let mut body = col().flex_1().id("props").overflow_y_scroll();
        let block = self.node();
        let (name, ty, icon, color) = if let Some(b) = block {
            let (i, c) = kind(&b.kind);
            (label(&b.name), label(&b.kind), i, c)
        } else if let Some(e) = self.group.edge.and_then(|i| self.group.idx.edges.get(i)) {
            (
                label(&e.from),
                format!("To {}", label(&e.to)),
                I::Link,
                BLUE,
            )
        } else {
            (
                "Process".into(),
                "Select a node or flow".into(),
                I::Workflow,
                BLUE,
            )
        };
        body = body.child(
            row()
                .p(px(16.))
                .gap(px(11.))
                .border_b_1()
                .border_color(rgb(LINE))
                .child(
                    row()
                        .size(px(36.))
                        .justify_center()
                        .rounded_lg()
                        .bg(rgb(SELECT))
                        .child(ic(icon, 21.).text_color(rgb(color))),
                )
                .child(
                    col()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(name),
                        )
                        .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child(ty)),
                ),
        );
        if let Some(b) = block {
            body = body.child(
                col()
                    .px(px(16.))
                    .pb(px(16.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(section("General"))
                    .child(div().mb(px(7.)).text_color(rgb(MUTED)).child("ID"))
                    .child(Input::new(&self.ident).text_size(px(13.))),
            );
            let text = &self.project.files[b.file].text;
            let stmts = b.statements(text);
            for (key, title) in [("input", "Inputs"), ("output", "Outputs")] {
                let mut rows = vec![];
                for s in &stmts {
                    if s.len() < 5 || &text[s[0].clone()] != key {
                        continue;
                    }
                    let end = s
                        .iter()
                        .find(|r| &text[(*r).clone()] == "=")
                        .unwrap_or(s.last().unwrap())
                        .start;
                    rows.push(
                        tap(
                            cx,
                            format!("port-{}", s[0].start),
                            Cmd::Goto(b.file, s[0].start),
                        )
                        .h(px(34.))
                        .mb(px(5.))
                        .px(px(9.))
                        .gap(px(7.))
                        .bg(rgb(CONTROL))
                        .border_1()
                        .border_color(rgb(LINE))
                        .rounded_md()
                        .child(ic(I::ArrowRight, 14.).text_color(rgb(if key == "input" {
                            BLUE
                        } else {
                            PURPLE
                        })))
                        .child(text[s[1].clone()].to_string())
                        .child(space())
                        .child(
                            div()
                                .text_color(rgb(GREEN))
                                .font_family("JetBrains Mono")
                                .text_size(px(11.))
                                .child(text[s[3].start..end].trim().to_string()),
                        ),
                    );
                }
                if !rows.is_empty() {
                    body = body.child(
                        col()
                            .px(px(16.))
                            .pb(px(10.))
                            .border_b_1()
                            .border_color(rgb(LINE))
                            .child(section(title))
                            .children(rows),
                    );
                }
            }
        }
        if let Some((_, _, title)) = self.editable() {
            body = body.child(
                col()
                    .px(px(16.))
                    .gap(px(6.))
                    .child(section("Logic"))
                    .child(div().text_color(rgb(MUTED)).child(title))
                    .child(Input::new(&self.logic).text_size(px(12.))),
            );
        }
        if let Some(b) = block {
            body = body.child(
                tap(cx, "reveal", Cmd::Goto(b.file, b.span.start))
                    .m(px(16.))
                    .h(px(33.))
                    .justify_center()
                    .gap(px(9.))
                    .rounded_md()
                    .bg(rgb(CONTROL))
                    .child(ic(I::Code, 16.))
                    .child("View in source"),
            );
        } else if self.group.edge.is_some() {
            body = body
                .child(
                    primary(cx, "insert-flow", Cmd::Menu(Popup::Insert), "Insert node").m(px(16.)),
                )
                .child(
                    tap(cx, "delete-flow", Cmd::DeleteFlow)
                        .mx(px(16.))
                        .text_color(rgb(RED))
                        .child("Delete flow"),
                );
        }
        shell.child(body)
    }
    fn source(&self, group: &Group, h: f32, cx: &mut Context<Self>) -> Div {
        let mut panel = col()
            .h(px(h))
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_t_1()
            .border_color(rgb(LINE))
            .child(
                bar()
                    .child(
                        tap(cx, "source", Cmd::Source)
                            .gap(px(6.))
                            .px(px(7.))
                            .h_full()
                            .when(!group.problems, |d| {
                                d.border_b_2().border_color(rgb(PURPLE))
                            })
                            .child(ic(I::Code, 16.).text_color(rgb(PURPLE)))
                            .child("Source"),
                    )
                    .child(
                        tap(cx, "problems", Cmd::Problems)
                            .px(px(6.))
                            .h_full()
                            .when(group.problems, |d| d.border_b_2().border_color(rgb(PURPLE)))
                            .child(format!("Problems   {}", self.errors.len())),
                    )
                    .child(space())
                    .child(tool(cx, "full-source", I::Maximize, Cmd::Expand))
                    .child(tool(cx, "hide-source", I::X, Cmd::Diagram)),
            );
        if group.problems {
            let mut list = col().flex_1().id("errors").overflow_y_scroll().p(px(12.));
            if self.errors.is_empty() {
                list = list.child("No problems found by BLKit");
            }
            for (i, (f, e)) in self.errors.iter().enumerate() {
                list = list.child(
                    tap(cx, format!("err-{i}"), Cmd::File(*f))
                        .text_color(rgb(RED))
                        .p(px(6.))
                        .child(format!("{}   {}", self.project.files[*f].path, e)),
                );
            }
            panel = panel.child(list);
        } else {
            panel = panel.child(
                div().flex_1().min_h_0().overflow_hidden().child(
                    Editor::new(&group.editor)
                        .appearance(false)
                        .bordered(false)
                        .h(relative(1.))
                        .font_family("JetBrains Mono")
                        .text_size(px(13.))
                        .aria_label("BL source"),
                ),
            );
        }
        panel
    }
    fn popup(&self, p: Popup, width: f32, cx: &mut Context<Self>) -> Div {
        use Popup::*;
        let mut items: Vec<(I, String, Cmd)> = vec![];
        let title = match p {
            Bar(menu) => return self.dropdown(menu, width, cx),
            Revision => {
                for rev in crate::revision::Revision::SUPPORTED {
                    let name = if rev == crate::revision::Revision::Current {
                        "Current"
                    } else {
                        "Previous"
                    };
                    items.push((
                        I::GitBranch,
                        format!("{}   ·   {name}", rev.short()),
                        Cmd::Pin(rev),
                    ));
                }
                "Pin BLKit revision in blkit.toml"
            }
            #[cfg(feature = "desktop")]
            Name(project) => {
                if project {
                    "New project"
                } else {
                    "New BL file"
                }
            }
            Projects => {
                for name in &self.git.status.projects {
                    items.push((
                        I::Folder,
                        name.clone(),
                        Cmd::Git(GitAction::Open(name.clone())),
                    ));
                }
                items.push((I::Plus, "New project…".into(), Cmd::CreateProject));
                items.push((
                    I::FolderOpen,
                    if cfg!(feature = "desktop") {
                        "Open Git folder…"
                    } else {
                        "Import project folder…"
                    }
                    .into(),
                    Cmd::Open(true),
                ));
                if cfg!(feature = "desktop") {
                    "Local projects"
                } else {
                    "Server projects"
                }
            }
            Export => {
                items.extend([
                    (I::Save, "Save current file".into(), Cmd::Save),
                    (I::Download, "Download project ZIP".into(), Cmd::Zip),
                ]);
                "Export"
            }
            Providers => {
                for (p, s) in [
                    (Provider::OpenAI, "OpenAI · Codex sign-in"),
                    (Provider::Ollama, "Ollama · local"),
                    (Provider::LMStudio, "LM Studio · local"),
                ] {
                    items.push((I::Bot, s.into(), Cmd::Provider(p)));
                }
                "Choose provider for a new chat"
            }
            Search | Processes => {
                items = self.search(cx);
                if p == Search {
                    "Files and symbols"
                } else {
                    "Processes"
                }
            }
            Insert => {
                let edges = &self.group.idx.edges;
                for (i, e) in edges.iter().enumerate() {
                    if self.group.edge.is_some_and(|j| j != i)
                        || self.group.edge.is_none()
                            && edges.iter().any(|e| e.from == self.group.selected)
                            && e.from != self.group.selected
                    {
                        continue;
                    }
                    for k in ["input_request", "pause_for", "decision_task", "xor_split"] {
                        items.push((
                            kind(k).0,
                            format!("{}   ·   {} → {}", label(k), e.from, e.to),
                            Cmd::Insert(i, k),
                        ));
                    }
                }
                "Insert a node on a flow"
            }
            Review => "Review agent changes",
            Diff => "Git diff",
            #[cfg(feature = "desktop")]
            Tools => "Desktop tools",
            Help => concat!("BL Studio · GPUI · ", env!("CARGO_PKG_VERSION")),
        };
        let mut body = col()
            .w(px(if p == Diff {
                850.
            } else if p == Review {
                600.
            } else {
                438.
            }))
            .max_w(relative(0.94))
            .p(px(14.))
            .gap(px(10.))
            .rounded_lg()
            .border_1()
            .border_color(rgb(0x4a4b5a))
            .bg(rgb(CONTROL))
            .shadow_lg()
            .occlude()
            .child(row().child(title).child(space()).child(tool(
                cx,
                "close-modal",
                I::X,
                Cmd::Dismiss,
            )));
        #[cfg(feature = "desktop")]
        if let Name(project) = p {
            body = body.child(Input::new(&self.query)).child(primary(
                cx,
                "create",
                if project {
                    Cmd::CreateProject
                } else {
                    Cmd::New
                },
                "Create",
            ));
        }
        #[cfg(feature = "desktop")]
        if p == Tools {
            let tools = &self.tools;
            body = body
                .child(
                    col()
                        .gap(px(7.))
                        .p(px(12.))
                        .bg(rgb(BG))
                        .rounded_md()
                        .children(tools.versions.iter().map(|v| div().child(v.clone()))),
                )
                .child(div().text_color(rgb(MUTED)).child(tools.notice));
            if !tools.busy {
                let mut buttons = row().gap(px(8.)).child(primary(
                    cx,
                    "refresh-tools",
                    Cmd::Tools(false),
                    "Refresh",
                ));
                if tools.login {
                    buttons = buttons.child(primary(
                        cx,
                        "login",
                        Cmd::Tools(true),
                        "Sign in with ChatGPT",
                    ));
                }
                body = body.child(buttons);
            }
        }
        if p == Search {
            body = body.child(Input::new(&self.query));
        }
        if p == Diff {
            body = body.child(self.git.diff());
        } else if p == Review {
            body = body.child(self.review(cx));
        } else if p == Help {
            body=body.child("Use + to insert a step on a flow. Connect two nodes with the link tool. Edit bindings directly in Source. Press Enter to commit properties.\n\nCtrl P   Search files and symbols\nCtrl Shift F   Search project\nCtrl S   Save active file\nCtrl Z   Undo   ·   Ctrl Shift Z   Redo\n\nAgent changes are reviewed before being applied. Export the project ZIP to keep all changes.");
        } else if items.is_empty() && matches!(p, Search | Processes | Insert) {
            body = body.child("No matches");
        } else {
            body = body.child(
                col()
                    .max_h(px(330.))
                    .id("items")
                    .overflow_y_scroll()
                    .children(items.into_iter().enumerate().map(|(n, (i, title, cmd))| {
                        tap(cx, format!("item-{n}"), cmd)
                            .flex_shrink_0()
                            .p(px(10.))
                            .gap(px(10.))
                            .child(ic(i, 16.))
                            .child(title)
                    })),
            );
        }
        div()
            .absolute()
            .inset_0()
            .bg(rgba(0x060710aa))
            .flex()
            .justify_center()
            .items_center()
            .child(body)
    }
    fn render_layout(
        &self,
        layout: &Layout,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let (horizontal, divider, ratio, first, second) = match layout {
            Layout::Split {
                horizontal,
                divider,
                ratio,
                first,
                second,
            } => (*horizontal, *divider, *ratio, first, second),
            Layout::Leaf(id) => {
                let id = *id;
                let group = if self.group.id == id {
                    &self.group
                } else {
                    &self.others[&id]
                };
                return self.editor_group(group, width, height, cx);
            }
        };
        let extent = ((if horizontal { width } else { height }) - 5.).max(1.);
        let min = if horizontal { 260_f32 } else { 180_f32 }.min(extent / 2.);
        let a = (extent * ratio).clamp(min, extent - min);
        let b = extent - a;
        let ratio = a / extent;
        let handle = div()
            .id(("divider", divider))
            .flex_shrink_0()
            .bg(rgb(LINE))
            .hover(|d| d.bg(rgb(ACCENT)))
            .map(|d| {
                if horizontal {
                    d.w(px(5.)).h_full().cursor_col_resize()
                } else {
                    d.h(px(5.)).w_full().cursor_row_resize()
                }
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, _, cx| {
                    if e.click_count == 2 {
                        s.layout.resize(divider, 0.5);
                        cx.notify();
                        return;
                    }
                    let origin = f32::from(if horizontal {
                        e.position.x
                    } else {
                        e.position.y
                    });
                    s.drag = Some(diagram::Drag::Divider {
                        divider,
                        horizontal,
                        origin,
                        ratio,
                        extent,
                    });
                }),
            );
        let part = |tree, size, cx: &mut Context<Self>| {
            if horizontal {
                self.render_layout(tree, size, height, cx)
            } else {
                self.render_layout(tree, width, size, cx)
            }
        };
        (if horizontal { row() } else { col() })
            .flex_shrink_0()
            .w(px(width))
            .h(px(height))
            .child(part(first, a, cx))
            .child(handle)
            .child(part(second, b, cx))
    }
    fn editor_group(&self, group: &Group, width: f32, height: f32, cx: &mut Context<Self>) -> Div {
        let id = group.id;
        let simulating = group.sim.is_some();
        let mut tabs = row()
            .h_full()
            .flex_1()
            .min_w_0()
            .id("tabs")
            .track_scroll(&group.tab_scroll)
            .overflow_x_scroll();
        for (index, &tab) in group.tabs.open.iter().enumerate() {
            let (title, icon, cmd) = match tab {
                Tab::File(i) => {
                    let path = &self.project.files[i].path;
                    (
                        if self.git.dirty(&self.project.files[i]) {
                            format!("{} •", base(path))
                        } else {
                            base(path).to_string()
                        },
                        badge(path).into_any_element(),
                        Cmd::File(i),
                    )
                }
                Tab::Chat(i) => {
                    let color = if self.chats[i].proposal.is_some() {
                        GREEN
                    } else {
                        PURPLE
                    };
                    (
                        self.chats[i].title(i),
                        ic(I::MessageSquare, 15.)
                            .text_color(rgb(color))
                            .into_any_element(),
                        Cmd::Thread(i),
                    )
                }
            };
            tabs = tabs.child(
                row()
                    .h_full()
                    .pr(px(8.))
                    .gap(px(5.))
                    .flex_shrink_0()
                    .border_r_1()
                    .border_color(rgb(LINE))
                    .when(tab == group.tabs.active, |d| {
                        d.border_t_2()
                            .border_color(rgb(if id == self.group.id { PURPLE } else { LINE }))
                            .bg(rgb(CONTROL))
                    })
                    .child(
                        tap(cx, format!("tab-{index}"), cmd)
                            .h_full()
                            .pl(px(11.))
                            .gap(px(7.))
                            .child(icon)
                            .on_drag(
                                groups::TabDrag {
                                    source: id,
                                    tab,
                                    title: title.clone(),
                                },
                                |drag, _, _, cx| cx.new(|_| drag.clone()),
                            )
                            .child(
                                div()
                                    .max_w(px((width - 209.).clamp(50., 156.)))
                                    .truncate()
                                    .child(title),
                            ),
                    )
                    .when(group.tabs.open.len() > 1 || !self.others.is_empty(), |d| {
                        d.child(
                            tool(cx, format!("close-tab-{index}"), I::X, Cmd::Close(tab))
                                .size(px(19.)),
                        )
                    }),
            );
        }
        let mut crumb = bar()
            .h(px(34.))
            .text_color(rgb(MUTED))
            .text_size(px(12.))
            .child(
                div().truncate().child(
                    self.project.files[group.active]
                        .path
                        .replace('/', "   /   "),
                ),
            );
        if let Some(p) = group.idx.processes.get(group.process) {
            crumb = crumb
                .child(ic(I::ChevronRight, 13.))
                .child(
                    tap(cx, "process", Cmd::Menu(Popup::Processes))
                        .gap(px(6.))
                        .child(ic(I::Workflow, 15.).text_color(rgb(BLUE)))
                        .child(div().truncate().child(p.name.clone())),
                )
                .child(space())
                .child(
                    tap(
                        cx,
                        "simulate",
                        Cmd::Sim(if simulating {
                            sim::Action::Close
                        } else {
                            sim::Action::Open
                        }),
                    )
                    .flex_shrink_0()
                    .gap(px(6.))
                    .px(px(8.))
                    .h(px(24.))
                    .rounded_md()
                    .bg(rgb(0x18342f))
                    .text_color(rgb(GREEN))
                    .child(ic(if simulating { I::X } else { I::Play }, 13.).text_color(rgb(GREEN)))
                    .when(width > 365., |d| {
                        d.child(if simulating {
                            "Exit simulation"
                        } else {
                            "Simulate"
                        })
                    }),
                );
        }
        let mut center = col().min_w_0().flex_1().h_full().bg(rgb(PANEL)).child(
            bar()
                .pl_0()
                .gap(px(2.))
                .child(tabs)
                .child(
                    tool(cx, "split-right", I::Columns2, Cmd::Split(Direction::Right)).tooltip(
                        |w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(r"Split right (Ctrl+\)")
                                .build(w, cx)
                        },
                    ),
                )
                .child(
                    tool(cx, "split-down", I::Rows2, Cmd::Split(Direction::Down)).tooltip(
                        |w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(r"Split down (Ctrl+Shift+\)")
                                .build(w, cx)
                        },
                    ),
                )
                .when(width > 485., |r| {
                    r.child(tool(cx, "sidebar", I::PanelLeft, Cmd::Left))
                })
                .when(group.tabs.chat().is_none(), |r| {
                    r.child(tool(cx, "bottom", I::PanelBottom, Cmd::Diagram))
                        .child(tool(cx, "right", I::PanelRight, Cmd::Right))
                }),
        );
        if let Some(i) = group.tabs.chat() {
            center = center.child(self.chat_panel(group, i, cx));
        } else {
            center = center.child(crumb);
            let available = (height - 73.).max(1.);
            let pane = if simulating {
                Pane::Diagram
            } else {
                group.pane
            };
            let bottom = match pane {
                Pane::Source => available,
                Pane::Diagram => 0.,
                Pane::Split => {
                    if group.bottom > 0. {
                        group.bottom.min((available - 190.).max(80.))
                    } else {
                        available * 0.36
                    }
                }
            };
            if pane != Pane::Source {
                center = center.child(self.diagram(group, width, available - bottom, bottom, cx));
            }
            if pane != Pane::Diagram {
                center = center.child(self.source(group, bottom, cx));
            }
        }
        let mut container = col()
            .id(("editor-group", id))
            .size_full()
            .relative()
            .overflow_hidden()
            .capture_any_mouse_down(cx.listener(move |s, _, w, cx| s.focus_group(id, w, cx)))
            .on_drag_move(
                cx.listener(move |s, e: &DragMoveEvent<groups::TabDrag>, _, cx| {
                    if e.bounds.contains(&e.event.position) {
                        let offset = e.event.position - e.bounds.origin;
                        let zone = Direction::drop_zone(
                            f32::from(offset.x) / width,
                            (f32::from(offset.y) - 39.) / (height - 39.).max(1.),
                        );
                        if s.drop_target != Some((id, zone)) {
                            s.drop_target = Some((id, zone));
                            cx.notify();
                        }
                    }
                }),
            )
            .on_drop(
                cx.listener(move |s, drag: &groups::TabDrag, w, cx| s.drop_tab(drag, id, w, cx)),
            )
            .child(center);
        if cx.has_active_drag()
            && let Some((target, zone)) = self.drop_target
            && target == id
        {
            use Direction::*;
            let (x, y, w, h) = match zone {
                Some(Left) => (0., 0., 0.5, 1.),
                Some(Right) => (0.5, 0., 0.5, 1.),
                Some(Up) => (0., 0., 1., 0.5),
                Some(Down) => (0., 0.5, 1., 0.5),
                None => (0., 0., 1., 1.),
            };
            container = container.child(
                div()
                    .absolute()
                    .left(px(x * width))
                    .top(px(y * height))
                    .w(px(w * width))
                    .h(px(h * height))
                    .bg(rgba(0xb59cff33))
                    .border_1()
                    .border_color(rgb(PURPLE)),
            );
        }
        div()
            .w(px(width))
            .h(px(height))
            .flex_shrink_0()
            .child(container)
    }
}
impl Render for Studio {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (width, height) = (
            f32::from(w.viewport_size().width),
            f32::from(w.viewport_size().height),
        );
        if width < 1. || height < 1. {
            return div().size_full().bg(rgb(BG));
        }
        if !self.git.connected() || self.git.opening {
            let splash = col()
                .size_full()
                .items_center()
                .justify_center()
                .gap(px(14.))
                .bg(rgb(BG))
                .text_color(rgb(FG))
                .child(
                    svg()
                        .data(include_bytes!("../../public/mark.svg"))
                        .size(px(42.))
                        .text_color(rgb(PURPLE)),
                )
                .child("BL Studio")
                .when(self.git.busy, |d| d.child("Opening workspace…"))
                .when(!self.git.busy, |d| {
                    d.child(self.git.error.clone()).child(primary(
                        cx,
                        "retry",
                        Cmd::Git(GitAction::Open(String::new())),
                        "Retry",
                    ))
                });
            #[cfg(feature = "desktop")]
            let splash = splash
                .child(primary(cx, "tools", Cmd::Tools(false), "Desktop tools"))
                .when(self.popup == Some(Popup::Tools), |d| {
                    d.child(self.popup(Popup::Tools, width, cx))
                });
            return splash;
        }
        let simulation = self.group.tabs.chat().is_none() && self.group.sim.is_some();
        let show_left = self.left && (!simulation || width >= 980.);
        let left = if show_left {
            (width * 0.193).clamp(248., 320.)
        } else {
            0.
        };
        let right = if simulation {
            (width * 0.255).clamp(295., 395.).min(width * 0.64)
        } else if (self.others.is_empty() && self.right && self.group.tabs.chat().is_none())
            || (!self.others.is_empty() && self.split_right)
        {
            (width * 0.19).clamp(240., 320.)
        } else {
            0.
        };
        let nav = col()
            .h_full()
            .flex_shrink_0()
            .w(px(47.))
            .py(px(12.))
            .gap(px(8.))
            .items_center()
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(activity(
                cx,
                "Explorer",
                I::Files,
                Cmd::Explorer,
                self.left && self.section == Section::Explorer,
            ))
            .child(activity(
                cx,
                "Source Control",
                I::GitBranch,
                Cmd::Control,
                self.left && self.section == Section::Control,
            ))
            .child(activity(
                cx,
                "Jobs",
                I::Clock,
                Cmd::Jobs(JobAction::List),
                self.left && self.section == Section::Jobs,
            ))
            .child(activity(
                cx,
                "Search",
                I::Search,
                Cmd::Find(false),
                self.left && self.section == Section::Search,
            ))
            .child(activity(
                cx,
                "Agent Chats",
                I::MessagesSquare,
                Cmd::Agents,
                self.left && self.section == Section::Agents,
            ))
            .child(space())
            .child(activity(
                cx,
                "Help",
                I::CircleQuestionMark,
                Cmd::Help,
                false,
            ));
        let center = self.render_layout(
            &self.layout,
            (width - left - right - 47.).max(1.),
            (height - 77.).max(1.),
            cx,
        );
        let mut main = row().flex_1().min_h_0().items_stretch().child(nav);
        if show_left {
            main = main.child(match self.section {
                Section::Control => self.source_control(left, cx),
                Section::Jobs => self.job_panel(left, cx),
                Section::Explorer => self.sidebar(left, cx),
                Section::Search => self.search_panel(left, cx),
                Section::Agents => self.chat_list(left, cx),
            });
        }
        main = main.child(center);
        if simulation {
            main = main.child(self.simulation_panel(right, cx));
        } else if right > 0. {
            main = main.child(self.properties(right, cx));
        }
        let pos = self.group.editor.read(cx).cursor_position();
        let status =
            row()
                .bg(rgb(CONTROL))
                .h(px(25.))
                .flex_shrink_0()
                .px(px(13.))
                .text_size(px(11.))
                .gap(px(12.))
                .text_color(rgb(MUTED))
                .border_t_1()
                .border_color(rgb(LINE))
                .child(ic(I::GitBranch, 14.))
                .child(tap(cx, "status-git", Cmd::Control).child(self.git.status.branch.clone()))
                .child(
                    tap(cx, "validation", Cmd::Problems)
                        .gap(px(6.))
                        .child(
                            ic(
                                if self.errors.is_empty() {
                                    I::CircleCheck
                                } else {
                                    I::CircleAlert
                                },
                                14.,
                            )
                            .text_color(rgb(if self.errors.is_empty() { GREEN } else { RED })),
                        )
                        .child(if self.errors.is_empty() {
                            "No problems".into()
                        } else {
                            format!("{} problems", self.errors.len())
                        }),
                )
                .child(
                    tap(cx, "current-project", Cmd::Menu(Popup::Projects))
                        .child(self.git.status.workspace.clone()),
                )
                .child(div().truncate().child(self.message.clone()))
                .child(space())
                .when(self.jobs.active() > 0, |r| {
                    r.child(
                        tap(cx, "active-jobs", Cmd::Jobs(JobAction::List))
                            .gap(px(5.))
                            .child(ic(I::Clock, 13.))
                            .child(format!("{} active", self.jobs.active())),
                    )
                })
                .when(self.group.tabs.chat().is_none() && width > 920., |r| {
                    r.child(format!(
                        "Ln {}, Col {}    UTF-8",
                        pos.line + 1,
                        pos.character + 1
                    ))
                })
                .child(
                    tap(cx, "blkit-rev", Cmd::Menu(Popup::Revision)).child(format!(
                        "BLKit  {}",
                        self.project
                            .revision()
                            .map_or("Unsupported", Revision::short)
                    )),
                )
                .child("GPUI");
        col()
            .size_full()
            .overflow_hidden()
            .bg(rgb(BG))
            .text_color(rgb(FG))
            .font_family("Inter Variable")
            .text_size(px(13.))
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                if s.menu_key(k.key.as_str(), w, cx) {
                    cx.stop_propagation();
                    w.prevent_default();
                    return;
                }
                let cmd = match k.key.as_str() {
                    "escape" => Cmd::Dismiss,
                    "\\" | "|" | "backslash" if k.modifiers.control || k.modifiers.platform => {
                        // GPUI Web reports a shifted backslash as a pipe without Shift.
                        Cmd::Split(if k.modifiers.shift || k.key.as_str() == "|" {
                            Direction::Down
                        } else {
                            Direction::Right
                        })
                    }
                    key if (k.modifiers.control || k.modifiers.platform)
                        && matches!(key, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") =>
                    {
                        Cmd::FocusGroup(key.parse::<usize>().unwrap() - 1)
                    }
                    "s" if k.modifiers.control || k.modifiers.platform => Cmd::Save,
                    "f" if k.modifiers.shift && (k.modifiers.control || k.modifiers.platform) => {
                        Cmd::Find(false)
                    }
                    "p" if k.modifiers.control || k.modifiers.platform => Cmd::Menu(Popup::Search),
                    "z" if (k.modifiers.control || k.modifiers.platform)
                        && s.popup.is_none()
                        && s.group.tabs.chat().is_none()
                        && s.group.sim.is_none()
                        && ![&s.ident, &s.logic, &s.commit, &s.find]
                            .iter()
                            .any(|input| input.focus_handle(cx).is_focused(w)) =>
                    {
                        Cmd::Undo(k.modifiers.shift)
                    }
                    _ => return,
                };
                cx.stop_propagation();
                w.prevent_default();
                s.run(cmd, w, cx);
            }))
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| s.moving(e, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|s, _, _, _| s.drag = None))
            .child(self.header(width, cx))
            .child(main)
            .child(status)
            .when_some(self.popup, |d, p| d.child(self.popup(p, width, cx)))
    }
}
