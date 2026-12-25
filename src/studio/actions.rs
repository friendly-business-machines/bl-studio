use super::*;
#[derive(Clone)]
pub(super) enum Cmd {
    Left,
    Explorer,
    Agents,
    Find(bool),
    Hit(usize, Range<usize>),
    Control,
    Jobs(JobAction),
    ToggleJob(u64),
    Pin(Revision),
    Git(GitAction),
    Commit,
    CreateProject,
    SaveFile(usize),
    Right,
    Source,
    Problems,
    Expand,
    Diagram,
    Help,
    #[cfg(feature = "desktop")]
    Tools(bool),
    Menu(Popup),
    Dismiss,
    Validate,
    Open(bool),
    New,

    Save,
    Zip,
    File(usize),
    Close(Tab),
    Split(Direction),
    Sim(sim::Action),
    Join,
    FocusGroup(usize),
    Show(Pane),
    SelectSource,
    Fold(String),
    Process(usize, usize),
    Goto(usize, usize),
    Node(String),
    Edge(usize),
    DeleteFlow,
    Insert(usize, &'static str),
    Connect,
    Undo(bool),
    Zoom(f32),
    Fit,
    Layout,
    Hand(bool),
    Send,
    NewChat,
    Thread(usize),
    Provider(Provider),
    Suggest(&'static str),
    Resolve(bool),
}
impl Studio {
    pub(super) fn search(&self, cx: &App) -> Vec<(I, String, Cmd)> {
        let mut results = Vec::new();
        let q = self.query.read(cx).value().to_lowercase();
        let only_processes = self.popup == Some(Popup::Processes);
        for (i, f) in self.project.files.iter().enumerate() {
            if !only_processes && f.path.to_lowercase().contains(&q) {
                results.push((I::FileText, f.path.clone(), Cmd::File(i)));
            }
            let mut process = 0;
            for b in blocks(i, &f.text) {
                if only_processes && b.kind != "process" {
                    continue;
                }
                let command = if b.kind == "process" {
                    process += 1;
                    Cmd::Process(i, process - 1)
                } else {
                    Cmd::Goto(i, b.span.start)
                };
                if only_processes || b.name.to_lowercase().contains(&q) {
                    results.push((
                        kind(&b.kind).0,
                        format!("{}   ·   {}", b.name, base(&f.path)),
                        command,
                    ));
                }
            }
        }
        results
    }
    #[cfg(feature = "desktop")]
    fn picker(&mut self, folder: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = platform::pick(folder) else {
            return;
        };
        if folder {
            if let Some(name) = path.to_str() {
                self.git_action(GitAction::Open(name.to_owned()), w, cx);
            }
            return;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return;
        };
        if !(name.ends_with(".bl") || name == "blkit.toml")
            || !crate::model::valid_path(name)
            || self.project.files.iter().any(|f| f.path == name)
        {
            self.message = "Choose a new .bl file or blkit.toml".into();
            return;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.message = "Cannot read this file".into();
            return;
        };
        self.checkpoint();
        self.project.files.push(crate::model::File {
            path: name.into(),
            text,
        });
        self.switch(self.project.files.len() - 1, w, cx);
        self.refresh(w, cx, true);
    }

    #[cfg(target_arch = "wasm32")]
    fn picker(&self, folder: bool, w: &mut Window, cx: &mut Context<Self>) {
        let input = platform::document()
            .get_element_by_id(if folder { "folder" } else { "open" })
            .unwrap()
            .unchecked_into::<web_sys::HtmlInputElement>();
        input.set_value("");
        let done = js_sys::Promise::new(&mut |yes, no| {
            input.set_onchange(Some(&yes));
            input.set_oncancel(Some(&no));
        });
        input.click();
        cx.spawn_in(w, async move |this, cx| {
            if JsFuture::from(done).await.is_err() {
                return;
            }
            let Some(files) = input.files() else { return };
            let project = platform::read_files(files, folder).await;
            let _ = cx.update(|w, cx| {
                this.update(cx, |s, cx| {
                    let Some(project) = project.ok().filter(|p| !p.files.is_empty()) else {
                        s.message = "No readable .bl files".into();
                        cx.notify();
                        return;
                    };
                    if folder {
                        if let Some(name) = platform::prompt(
                            "Upload this folder’s BL files to a new server project",
                            &project.name,
                        ) {
                            let files = project
                                .files
                                .into_iter()
                                .map(|f| (f.path, f.text))
                                .collect();
                            s.git_action(GitAction::Import { name, files }, w, cx);
                        }
                        return;
                    } else {
                        if project
                            .files
                            .iter()
                            .any(|f| s.project.files.iter().any(|x| x.path == f.path))
                        {
                            s.message = "A file with this path is already open".into();
                            cx.notify();
                            return;
                        }
                        let i = s.project.files.len();
                        s.checkpoint();
                        s.project.files.extend(project.files);
                        s.switch(i, w, cx);
                    }
                    s.refresh(w, cx, true);
                })
            });
        })
        .detach();
    }
    fn name_for(
        &mut self,
        project: bool,
        previous: Option<Popup>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let default = if project {
            "my-project"
        } else {
            "processes/workflow.bl"
        };
        #[cfg(feature = "desktop")]
        {
            if previous == Some(Popup::Name(project)) {
                self.focus.focus(w, cx);
                return Some(self.query.read(cx).value().trim().to_owned());
            }
            self.popup = Some(Popup::Name(project));
            self.query.update(cx, |state, cx| {
                state.set_value(default, w, cx);
                state.focus(w, cx);
            });
            None
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (previous, w, cx);
            platform::prompt(
                if project {
                    "New project"
                } else {
                    "New BL file"
                },
                default,
            )
        }
    }

    pub(super) fn run(&mut self, cmd: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        let previous = self.popup.take();
        self.menu_row = None;
        self.typing = false;
        use Cmd::*;
        if self.group.tabs.chat().is_some()
            && matches!(
                cmd,
                Show(_)
                    | Sim(_)
                    | Problems
                    | Source
                    | Process(..)
                    | Goto(..)
                    | Node(_)
                    | Right
                    | Zoom(_)
                    | Fit
                    | Layout
                    | SelectSource
                    | Connect
                    | Menu(Popup::Insert)
            )
        {
            self.activate(Tab::File(self.group.active), w, cx);
        }
        if matches!(
            cmd,
            Show(_)
                | Source
                | Problems
                | Diagram
                | Right
                | Process(..)
                | Connect
                | Menu(Popup::Insert)
                | Goto(..)
                | Edge(_)
        ) {
            self.group.sim = None;
        }
        match cmd {
            Sim(action) => self.simulate(action, w, cx),
            Left => self.left = !self.left,
            Find(clear) => {
                self.left = true;
                self.section = Section::Search;
                self.find.update(cx, |s, cx| {
                    if clear {
                        s.set_value("", w, cx);
                    }
                    s.focus(w, cx);
                });
            }
            Hit(file, range) => {
                self.run(Goto(file, range.start), w, cx);
                self.group
                    .editor
                    .update(cx, |s, cx| s.set_selected_range(range, cx));
            }
            Agents => {
                self.section = Section::Agents;
                self.left = true;
            }
            Explorer => {
                self.section = Section::Explorer;
                self.left = true;
            }
            Control => {
                self.left = true;
                self.section = Section::Control;
                if self.git.connected() {
                    self.git_action(GitAction::Status, w, cx);
                }
            }
            Jobs(action) => self.job_action(action, w, cx),
            ToggleJob(id) => self.job_toggle(id),
            Pin(rev) => {
                self.checkpoint();
                let i = match self
                    .project
                    .files
                    .iter()
                    .position(|f| f.path == "blkit.toml")
                {
                    Some(i) => i,
                    None => {
                        self.project.files.push(crate::model::File {
                            path: "blkit.toml".into(),
                            text: default_manifest(),
                        });
                        self.project.files.len() - 1
                    }
                };
                let file = &mut self.project.files[i];
                file.text = rev.pin(&file.text);
                self.switch(i, w, cx);
                self.refresh(w, cx, true);
                self.message = "Revision pinned · Save blkit.toml to use it for jobs".into();
                self.jobs.error.clear();
            }
            Git(action) => self.git_action(action, w, cx),
            SaveFile(i) => {
                let file = &self.project.files[i];
                self.git_action(
                    GitAction::Save {
                        path: file.path.clone(),
                        original: self.git.originals.get(&file.path).cloned(),
                        text: file.text.clone(),
                    },
                    w,
                    cx,
                );
            }
            CreateProject => {
                if let Some(name) = self.name_for(true, previous, w, cx) {
                    let text = "namespace workflow;\nversion \"1.0\";\n\nstart_event start {}\nend_event done {}\n\nprocess workflow {\n  flow start -> done;\n}\n";
                    let files = vec![
                        ("processes/workflow.bl".to_owned(), text.into()),
                        ("blkit.toml".into(), default_manifest()),
                    ];
                    self.git_action(GitAction::Import { name, files }, w, cx);
                }
            }
            Commit => {
                let message = self.commit.read(cx).value().trim().to_owned();
                let index = self.git.status.index.clone();
                if message.is_empty() || index.is_empty() {
                    self.git.error = "Stage files and enter a commit message first.".into();
                } else if platform::confirm(&format!(
                    "Commit all staged changes on {}?\n\n{message}",
                    self.git.status.branch
                )) {
                    self.git_action(GitAction::Commit { message, index }, w, cx);
                }
            }
            Right if self.others.is_empty() => self.right = !self.right,
            Right => self.split_right = !self.split_right,
            Show(pane) => {
                self.group.pane = pane;
                self.group.problems = false;
            }
            SelectSource => {
                self.run(Source, w, cx);
                let len = self.file().text.len();
                self.group.editor.update(cx, |s, cx| {
                    s.focus(w, cx);
                    s.set_selected_range(0..len, cx);
                });
            }
            Source => {
                self.group.pane = if self.group.pane == Pane::Diagram {
                    Pane::Split
                } else {
                    self.group.pane
                };
                self.group.problems = false;
            }
            Problems => {
                self.group.problems = true;
                if self.group.pane == Pane::Diagram {
                    self.group.pane = Pane::Split;
                }
            }
            Expand => {
                self.group.pane = if self.group.pane == Pane::Source {
                    Pane::Split
                } else {
                    Pane::Source
                }
            }
            Diagram => {
                self.group.pane = if self.group.pane == Pane::Diagram {
                    Pane::Split
                } else {
                    Pane::Diagram
                }
            }
            #[cfg(feature = "desktop")]
            Tools(login) => {
                self.popup = Some(Popup::Tools);
                if !self.tools.busy {
                    self.tools.busy = true;
                    self.tools.notice = if login {
                        "Complete Codex sign-in in your browser."
                    } else {
                        "Checking tools…"
                    };
                    cx.spawn_in(w, async move |this, cx| {
                        let tools = platform::tools(login).await;
                        let _ = cx.update(|_, cx| {
                            this.update(cx, |s, cx| {
                                s.tools = tools;
                                cx.notify();
                            })
                        });
                    })
                    .detach();
                }
            }
            Help => self.popup = Some(Popup::Help),
            Menu(menu) => {
                if !matches!(menu, Popup::Bar(_)) || previous != Some(menu) {
                    self.popup = Some(menu);
                }
                if menu == Popup::Search {
                    self.query.update(cx, |s, cx| {
                        s.set_value("", w, cx);
                        s.focus(w, cx);
                    });
                }
            }
            Dismiss => {
                if previous.is_none() {
                    self.group.sim = None;
                }
                self.group.hand = false;
                self.group.connecting = false;
            }
            Validate => {
                self.errors = self.project.problems();
                if self.errors.is_empty() {
                    self.message = "BLKit validation passed".into();
                } else {
                    self.run(Problems, w, cx);
                }
            }
            Open(folder) => self.picker(folder, w, cx),
            New => {
                if let Some(path) = self.name_for(false, previous, w, cx) {
                    let id = base(&path).trim_end_matches(".bl").replace('-', "_");
                    if crate::model::valid_path(&path)
                        && path.ends_with(".bl")
                        && identifier(&id)
                        && !self.project.files.iter().any(|f| f.path == path)
                    {
                        let text = format!(
                            "namespace {id};\nversion \"1.0\";\n\nstart_event start {{}}\nend_event done {{}}\n\nprocess {id} {{\n  flow start -> done;\n}}\n"
                        );
                        self.checkpoint();
                        self.project.files.push(crate::model::File { path, text });
                        self.switch(self.project.files.len() - 1, w, cx);
                        self.refresh(w, cx, true);
                    } else {
                        self.message = "Choose a unique, valid .bl path".into();
                    }
                }
            }
            Save => self.run(SaveFile(self.group.active), w, cx),
            Zip => {
                if !self
                    .project
                    .archive()
                    .is_ok_and(|d| platform::download(&format!("{}.zip", self.project.name), &d))
                {
                    self.message = "Export failed".into();
                }
            }
            File(i) => self.activate(Tab::File(i), w, cx),
            Close(tab) => self.close_tab(tab, w, cx),
            Split(direction) => self.split_active(direction, w, cx),
            Join => self.join_groups(w, cx),
            FocusGroup(n) => {
                if let Some(&id) = self.layout.order().get(n) {
                    self.focus_group(id, w, cx);
                    self.activate(self.group.tabs.active, w, cx);
                }
            }
            Fold(path) => {
                if !self.collapsed.remove(&path) {
                    self.collapsed.insert(path);
                }
            }
            Process(f, i) => {
                if f != self.group.active {
                    self.switch(f, w, cx);
                }
                self.group.process = i;
                self.group.pane = Pane::Split;
                self.reset_layout();
                self.refresh(w, cx, false);
                self.select_first(w, cx);
            }
            Goto(f, at) => {
                if f != self.group.active {
                    self.switch(f, w, cx);
                }
                self.run(Source, w, cx);
                self.reveal(at, cx);
                self.group.editor.update(cx, |s, cx| s.focus(w, cx));
            }
            Node(id) => {
                if self.group.connecting
                    && !self.group.selected.is_empty()
                    && self.group.selected != id
                    && let Some(p) = self.group.idx.processes.get(self.group.process)
                {
                    let pos = p.body.end;
                    let flow = format!("  flow {} -> {id};\n", self.group.selected);
                    self.checkpoint();
                    self.text().insert_str(pos, &flow);
                    self.refresh(w, cx, true);
                    self.group.connecting = false;
                }
                self.select(id, w, cx);
            }
            Edge(i) => {
                self.group.edge = Some(i);
                self.group.selected.clear();
                if self.others.is_empty() {
                    self.right = true;
                } else {
                    self.split_right = true;
                }
                self.fields(w, cx);
                self.reveal(self.group.idx.edges[i].span.start, cx);
            }
            DeleteFlow => {
                if let Some(i) = self.group.edge.take() {
                    let range = self.group.idx.edges[i].span.clone();
                    self.checkpoint();
                    self.text().replace_range(range, "");
                    self.refresh(w, cx, true);
                }
            }
            Insert(i, k) => {
                let mut id = k.to_string();
                let mut n = 1;
                while self.group.idx.node(&id).is_some() {
                    id = format!("{k}_{n}");
                    n += 1;
                }
                let p = self.group.idx.processes[self.group.process].clone();
                let e = self.group.idx.edges[i].clone();
                self.checkpoint();
                insert_node(self.text(), &p, &e, k, &id);
                self.reset_layout();
                self.refresh(w, cx, true);
                self.select(id, w, cx);
            }
            Connect => {
                self.group.connecting = !self.group.connecting;
                self.group.hand = false;
                self.message = if self.group.connecting {
                    "Select nodes to connect"
                } else {
                    ""
                }
                .into();
            }
            Undo(redo) => {
                let state = if redo {
                    self.redo.pop()
                } else {
                    self.undo.pop()
                };
                if let Some(state) = state {
                    let current = self.snapshot();
                    if redo {
                        self.undo.push(current)
                    } else {
                        self.redo.push(current)
                    }
                    self.restore(state, w, cx);
                }
            }
            Zoom(d) => self.group.zoom = (self.group.zoom + d).clamp(0.25, 3.),
            Fit => {
                self.group.zoom = 1.;
                self.group.pan = Point::default();
            }
            Layout => self.reset_layout(),
            Hand(on) => {
                self.group.hand = on;
                self.group.connecting = false;
            }
            Send => self.send(w, cx),
            NewChat => {
                self.section = Section::Agents;
                self.left = true;
                let provider = self
                    .group
                    .tabs
                    .chat()
                    .map(|i| &self.chats[i])
                    .or_else(|| self.chats.last())
                    .map(|c| c.provider)
                    .unwrap_or_default();
                self.new_chat(provider, w, cx);
            }
            Thread(i) => self.activate(Tab::Chat(i), w, cx),
            Provider(p) => {
                if let Some(i) = self.group.tabs.chat()
                    && self.chats[i].provider != p
                {
                    if self.chats[i].messages.is_empty() {
                        self.chats[i].provider = p;
                    } else {
                        self.new_chat(p, w, cx);
                    }
                }
            }
            Suggest(text) => {
                if let Some(i) = self.group.tabs.chat() {
                    self.chats[i].composer.update(cx, |s, cx| {
                        s.set_value(text, w, cx);
                        s.focus(w, cx);
                    });
                }
            }
            Resolve(apply) => {
                self.resolve(apply, w, cx);
                self.focus.focus(w, cx);
            }
        }
        cx.notify();
    }
}

fn default_manifest() -> String {
    "[project]\nname = \"workflow\"\nblkit = \"0.1.0\"\nbuild_target = \"crate\"\n".into()
}
