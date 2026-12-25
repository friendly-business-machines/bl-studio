use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum TopMenu {
    File,
    Edit,
    View,
    Diagram,
    Agent,
    Jobs,
    Help,
}
use TopMenu::*;

const MENUS: [(TopMenu, &str, f32); 7] = [
    (File, "File", 42.),
    (Edit, "Edit", 44.),
    (View, "View", 53.),
    (Diagram, "Diagram", 75.),
    (Agent, "Agent", 60.),
    (Jobs, "Jobs", 46.),
    (Help, "Help", 48.),
];
type Entry = (&'static str, &'static str, Cmd, bool);

impl Studio {
    fn entries(&self, menu: TopMenu) -> Vec<Entry> {
        let diagram = !self.group.idx.processes.is_empty();
        match menu {
            File => vec![
                ("New BL file…", "", Cmd::New, true),
                ("New project…", "", Cmd::CreateProject, true),
                (
                    if cfg!(feature = "desktop") {
                        "Open Git folder…"
                    } else {
                        "Import project folder…"
                    },
                    "",
                    Cmd::Open(true),
                    true,
                ),
                ("Open project…", "", Cmd::Menu(Popup::Projects), true),
                ("Add files…", "", Cmd::Open(false), true),
                ("Save file", "Ctrl S", Cmd::Save, true),
                ("Download project ZIP", "", Cmd::Zip, true),
                (
                    "Close tab",
                    "",
                    Cmd::Close(self.group.tabs.active),
                    self.group.tabs.open.len() > 1 || !self.others.is_empty(),
                ),
            ],
            Edit => vec![
                ("Undo", "Ctrl Z", Cmd::Undo(false), !self.undo.is_empty()),
                (
                    "Redo",
                    "Ctrl Shift Z",
                    Cmd::Undo(true),
                    !self.redo.is_empty(),
                ),
                ("Search project", "Ctrl Shift F", Cmd::Find(false), true),
                ("Select all source", "", Cmd::SelectSource, true),
                (
                    "Find files and symbols",
                    "Ctrl P",
                    Cmd::Menu(Popup::Search),
                    true,
                ),
            ],
            View => vec![
                ("Toggle sidebar", "", Cmd::Left, true),
                ("Source Control", "", Cmd::Control, true),
                ("Jobs", "", Cmd::Jobs(JobAction::List), true),
                ("Toggle properties", "", Cmd::Right, true),
                ("Diagram and source", "", Cmd::Show(Pane::Split), diagram),
                ("Diagram only", "", Cmd::Show(Pane::Diagram), diagram),
                ("Source only", "", Cmd::Show(Pane::Source), true),
                ("Problems", "", Cmd::Problems, true),
                ("Split right", r"Ctrl \", Cmd::Split(Direction::Right), true),
                (
                    "Split down",
                    r"Ctrl Shift \",
                    Cmd::Split(Direction::Down),
                    true,
                ),
                ("Join all groups", "", Cmd::Join, !self.others.is_empty()),
            ],
            Diagram => vec![
                ("Go to process…", "", Cmd::Menu(Popup::Processes), true),
                (
                    "Insert node…",
                    "",
                    Cmd::Menu(Popup::Insert),
                    !self.group.idx.edges.is_empty(),
                ),
                ("Connect nodes", "", Cmd::Connect, diagram),
                ("Zoom in", "", Cmd::Zoom(0.1), diagram),
                ("Zoom out", "", Cmd::Zoom(-0.1), diagram),
                ("Fit to view", "", Cmd::Fit, diagram),
                ("Reset layout", "", Cmd::Layout, diagram),
                ("Validate project", "", Cmd::Validate, true),
                ("Simulate process", "", Cmd::Sim(sim::Action::Open), diagram),
            ],
            Agent => vec![
                ("New chat", "", Cmd::NewChat, true),
                ("Show agent chats", "", Cmd::Agents, true),
            ],
            Jobs => vec![
                ("Show jobs", "", Cmd::Jobs(JobAction::List), true),
                (
                    "Run project tests",
                    "",
                    Cmd::Jobs(JobAction::Start(JobKind::Tests)),
                    true,
                ),
                (
                    "Transpile to Rust",
                    "",
                    Cmd::Jobs(JobAction::Start(JobKind::Transpile)),
                    true,
                ),
                (
                    "Choose BLKit revision…",
                    "",
                    Cmd::Menu(Popup::Revision),
                    true,
                ),
            ],
            Help => vec![
                #[cfg(feature = "desktop")]
                ("Desktop tools…", "", Cmd::Tools(false), true),
                ("BL Studio shortcuts", "", Cmd::Help, true),
            ],
        }
    }

    pub(super) fn menu_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(Popup::Bar(menu)) = self.popup else {
            return false;
        };
        let items = self.entries(menu);
        match key {
            "left" | "right" => {
                let index = MENUS.iter().position(|m| m.0 == menu).unwrap();
                let delta = if key == "left" { MENUS.len() - 1 } else { 1 };
                self.popup = Some(Popup::Bar(MENUS[(index + delta) % MENUS.len()].0));
                self.menu_row = None;
            }
            "up" | "down" => {
                let n = items.len();
                let delta = if key == "up" { n - 1 } else { 1 };
                let mut i = self.menu_row.unwrap_or(n - delta);
                for _ in 0..n {
                    i = (i + delta) % n;
                    if items[i].3 {
                        self.menu_row = Some(i);
                        break;
                    }
                }
            }
            "enter" => {
                if let Some((_, _, cmd, true)) = self.menu_row.and_then(|i| items.get(i)) {
                    self.run(cmd.clone(), w, cx);
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }

    pub(super) fn menu_bar(&self, cx: &mut Context<Self>) -> Div {
        row().children(MENUS.map(|(menu, title, width)| {
            tap(cx, format!("menu-{title}"), Cmd::Menu(Popup::Bar(menu)))
                .w(px(width))
                .h(px(30.))
                .rounded_md()
                .justify_center()
                .when(self.popup == Some(Popup::Bar(menu)), |d| d.bg(rgb(SELECT)))
                .on_hover(cx.listener(move |s, hovered: &bool, _, cx| {
                    if *hovered && matches!(s.popup,Some(Popup::Bar(m)) if m!=menu) {
                        s.menu_row = None;
                        s.popup = Some(Popup::Bar(menu));
                        cx.notify();
                    }
                }))
                .child(title)
        }))
    }

    pub(super) fn dropdown(&self, menu: TopMenu, width: f32, cx: &mut Context<Self>) -> Div {
        let x = MENUS
            .iter()
            .take_while(|m| m.0 != menu)
            .map(|m| m.2)
            .sum::<f32>();
        let mut list = col()
            .absolute()
            .left(px(0.))
            .top(px(0.))
            .w(px(252.))
            .bg(rgb(CONTROL))
            .border_1()
            .border_color(rgb(0x454554))
            .rounded_md()
            .shadow_lg()
            .p(px(5.))
            .occlude();
        for (index, (title, shortcut, cmd, enabled)) in self.entries(menu).into_iter().enumerate() {
            if matches!(
                (menu, index),
                (File, 5 | 7) | (View, 4 | 8) | (Edit, 2) | (Diagram, 3 | 7)
            ) {
                list = list.child(div().h(px(1.)).my(px(4.)).bg(rgb(0x3e404e)));
            }
            let item = row()
                .h(px(30.))
                .px(px(10.))
                .rounded_sm()
                .when(!enabled, |d| d.opacity(0.45))
                .when(self.menu_row == Some(index), |d| d.bg(rgb(SELECT)))
                .child(title)
                .child(space())
                .child(
                    div()
                        .text_color(rgb(MUTED))
                        .text_size(px(12.))
                        .child(shortcut),
                );
            list = list.child(item.id(("menu-row", index)).when(enabled, |d| {
                d.cursor_pointer()
                    .on_hover(cx.listener(move |s, h: &bool, _, cx| {
                        if *h {
                            s.menu_row = Some(index);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        cx.stop_propagation();
                        s.run(cmd.clone(), w, cx);
                    }))
            }));
        }
        let start = if width > 840. { 132. } else { 48. };
        div()
            .absolute()
            .inset_0()
            .top(px(42.))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.popup = None;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(
                list.left(px((start + x).min(width - 254.).max(0.)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
            )
    }
}
