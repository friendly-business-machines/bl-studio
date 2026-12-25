use super::*;

pub(super) struct Chat {
    pub composer: Entity<InputState>,
    pub messages: Vec<Message>,
    pub scroll: ScrollHandle,
    pub proposal: Option<Proposal>,
    pub provider: Provider,
}
impl Chat {
    pub fn title(&self, i: usize) -> String {
        self.messages
            .first()
            .map(|m| m.text.chars().take(32).collect())
            .unwrap_or_else(|| format!("New chat {}", i + 1))
    }
    pub fn answer(&mut self, text: impl Into<String>) {
        self.scroll.scroll_to_bottom();
        self.messages.push(Message {
            user: false,
            text: text.into(),
        });
    }
}

impl Studio {
    pub(super) fn new_chat(&mut self, provider: Provider, w: &mut Window, cx: &mut Context<Self>) {
        let composer =
            cx.new(|cx| InputState::new(w, cx).placeholder("Ask about or edit .bl files…"));
        cx.subscribe_in(&composer, w, |this, input, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && this
                    .group
                    .tabs
                    .chat()
                    .is_some_and(|i| this.chats[i].composer == *input)
            {
                this.send(w, cx);
            }
            cx.notify();
        })
        .detach();
        let i = self.chats.len();
        self.chats.push(Chat {
            composer,
            provider,
            messages: vec![],
            proposal: None,
            scroll: ScrollHandle::new(),
        });
        self.activate(Tab::Chat(i), w, cx);
    }
    pub(super) fn send(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.group.tabs.chat() else {
            return;
        };
        if self.pending.is_some() || self.chats[i].proposal.is_some() {
            return;
        }
        let text = self.chats[i].composer.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.chats[i]
            .composer
            .update(cx, |s, cx| s.set_value("", w, cx));
        let chat = &mut self.chats[i];
        chat.messages.push(Message { user: true, text });
        chat.scroll.scroll_to_bottom();
        let base = self.project.clone();
        let req = AgentRequest {
            workspace: self.git.status.workspace.clone(),
            request: base.request(self.group.active, &chat.messages, chat.provider),
        };
        let generation = self.generation;
        self.pending = Some(i);
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            let result = browser::post::<Reply>("/agent", req).await;
            let _ = this.update(cx, |s, cx| {
                if s.generation != generation {
                    return;
                }
                s.pending = None;
                let chat = &mut s.chats[i];
                match result {
                    Ok(reply) => {
                        chat.answer(reply.message);
                        if !reply.edits.is_empty() {
                            match Proposal::new(base, reply.edits) {
                                Ok(p) => chat.proposal = Some(p),
                                Err(e) => chat.answer(e),
                            }
                        }
                    }
                    Err(e) => chat.answer(e),
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn resolve(&mut self, apply: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.group.tabs.chat() else {
            return;
        };
        let Some(p) = self.chats[i].proposal.take() else {
            return;
        };
        if !apply {
            self.chats[i].answer("Changes discarded.");
            return;
        }
        match p.apply(&self.project) {
            Ok(project) => {
                let first = project
                    .files
                    .iter()
                    .position(|f| f.path == p.edits[0].path)
                    .unwrap();
                if let Some(g) = self.others.values().find(|g| {
                    g.tabs.chat().is_none()
                        && (g.active == first || self.project.related(g.active).contains(&first))
                }) {
                    self.focus_group(g.id, w, cx);
                }
                self.checkpoint();
                self.project = project;
                if !p.edits.iter().any(|e| e.path == self.file().path)
                    && !self.project.related(self.group.active).contains(&first)
                {
                    self.switch(first, w, cx);
                }
                self.activate(Tab::File(self.group.active), w, cx);
                self.group.edge = None;
                self.refresh(w, cx, true);
                self.group
                    .positions
                    .retain(|id, _| self.group.idx.node(id).is_some());
                if self.node().is_none() {
                    self.select_first(w, cx);
                } else if let Some(b) = self.node()
                    && b.file == self.group.active
                {
                    self.reveal(b.span.start, cx);
                }
                self.chats[i].answer("Applied. Use Undo to revert.");
            }
            Err(e) => self.chats[i].answer(e),
        }
    }
    pub(super) fn chat_list(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let mut list = col().id("chat-list").min_h_0().overflow_y_scroll();
        for (i, chat) in self.chats.iter().enumerate().rev() {
            let (status, color) = if self.pending == Some(i) {
                ("Working…", BLUE)
            } else if chat.proposal.is_some() {
                ("Review edits", GREEN)
            } else if !chat.composer.read(cx).value().is_empty() {
                ("Draft", GOLD)
            } else {
                (
                    match chat.provider {
                        Provider::OpenAI => "OpenAI",
                        Provider::Ollama => "Ollama",
                        Provider::LMStudio => "LM Studio",
                    },
                    MUTED,
                )
            };
            list = list.child(
                tap(cx, format!("chat-{i}"), Cmd::Thread(i))
                    .h(px(48.))
                    .flex_shrink_0()
                    .px(px(16.))
                    .gap(px(10.))
                    .when(self.group.tabs.chat() == Some(i), |d| d.bg(rgb(SELECT)))
                    .child(ic(I::MessageSquare, 16.).text_color(rgb(PURPLE)))
                    .child(
                        col()
                            .min_w_0()
                            .flex_1()
                            .gap(px(3.))
                            .child(div().truncate().child(chat.title(i)))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(color))
                                    .child(status),
                            ),
                    ),
            );
        }
        if self.chats.is_empty() {
            list = list.child(
                tap(cx, "start-chat", Cmd::NewChat)
                    .mx(px(12.))
                    .px(px(9.))
                    .h(px(32.))
                    .rounded_md()
                    .gap(px(8.))
                    .text_color(rgb(PURPLE))
                    .child(ic(I::Bot, 16.).text_color(rgb(PURPLE)))
                    .child("Start a new chat"),
            );
        }
        col()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                row()
                    .flex_shrink_0()
                    .h(px(39.))
                    .px(px(12.))
                    .gap(px(7.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(heading("AGENT CHATS"))
                    .child(space())
                    .child(
                        tool(cx, "new-chat", I::Plus, Cmd::NewChat).tooltip(|w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new("New chat").build(w, cx)
                        }),
                    ),
            )
            .child(list)
    }

    pub(super) fn chat_panel(&self, group: &Group, i: usize, cx: &mut Context<Self>) -> Div {
        let chat = &self.chats[i];
        let mut log = col()
            .gap(px(22.))
            .py(px(22.))
            .flex_1()
            .min_h_0()
            .id(("chat-log", i))
            .track_scroll(&chat.scroll)
            .overflow_y_scroll();
        if chat.messages.is_empty() {
            log = log
                .child(space())
                .child(
                    col()
                        .items_center()
                        .gap(px(14.))
                        .flex_shrink_0()
                        .child(
                            row()
                                .size(px(48.))
                                .rounded_xl()
                                .justify_center()
                                .bg(rgb(SELECT))
                                .child(ic(I::Bot, 26.).text_color(rgb(PURPLE))),
                        )
                        .child(
                            div()
                                .text_size(px(22.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("How can I help with this project?"),
                        )
                        .child(div().text_color(rgb(MUTED)).child(
                            "Ask about a process or review proposed changes before applying them.",
                        ))
                        .children(
                            [
                                ("Explain the current process", I::Workflow),
                                ("Check this project for missing routes", I::GitBranch),
                                ("Suggest ways to simplify this process", I::Bot),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(n, (text, icon))| {
                                tap(cx, format!("suggest-{n}"), Cmd::Suggest(text))
                                    .w(px(354.))
                                    .max_w_full()
                                    .h(px(38.))
                                    .px(px(12.))
                                    .border_1()
                                    .border_color(rgb(LINE))
                                    .rounded_md()
                                    .gap(px(10.))
                                    .child(ic(icon, 16.).text_color(rgb(PURPLE)))
                                    .child(text)
                                    .child(space())
                                    .child(ic(I::ArrowRight, 14.))
                            }),
                        ),
                )
                .child(space());
        }
        for m in &chat.messages {
            let (name, icon, color) = if m.user {
                ("You", I::User, BLUE)
            } else {
                ("Assistant", I::Bot, PURPLE)
            };
            log = log.child(
                col()
                    .flex_shrink_0()
                    .gap(px(8.))
                    .child(
                        row()
                            .gap(px(8.))
                            .text_color(rgb(color))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(ic(icon, 16.).text_color(rgb(color)))
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(22.))
                            .child(m.text.clone()),
                    ),
            );
        }
        if self.pending == Some(i) {
            log = log.child(div().text_color(rgb(PURPLE)).child("Waiting for model…"));
        }
        let mut panel = col()
            .flex_1()
            .min_h_0()
            .w_full()
            .max_w(px(800.))
            .px(px(24.))
            .pb(px(16.))
            .gap(px(12.))
            .child(log);
        if let Some(p) = &chat.proposal {
            panel = panel.child(
                row()
                    .px(px(12.))
                    .py(px(10.))
                    .rounded_md()
                    .bg(rgb(PANEL))
                    .gap(px(10.))
                    .child(ic(I::FileText, 16.).text_color(rgb(PURPLE)))
                    .child(format!(
                        "{} proposed edit{}",
                        p.edits.len(),
                        if p.edits.len() == 1 { "" } else { "s" }
                    ))
                    .child(space())
                    .child(
                        tap(cx, "discard", Cmd::Resolve(false))
                            .p(px(5.))
                            .child("Discard"),
                    )
                    .child(primary(
                        cx,
                        "review",
                        Cmd::Menu(Popup::Review),
                        "Review edits",
                    )),
            );
        }
        let blocked = self.pending.is_some() || chat.proposal.is_some();
        panel = panel.child(col().flex_shrink_0().gap(px(14.)).p(px(12.)).bg(rgb(CONTROL))
            .border_1().border_color(rgb(0x494959)).rounded_lg()
            .child(Input::new(&chat.composer).appearance(false).text_size(px(14.)))
            .child(row().gap(px(12.))
                .child(tap(cx, "providers", Cmd::Menu(Popup::Providers)).p(px(5.)).gap(px(6.))
                    .child(ic(I::Bot,16.).text_color(rgb(PURPLE))).child(format!("{:?}", chat.provider)).child(ic(I::ChevronDown,12.)))
                .child(space())
                .when(self.pending.is_some() && self.pending!=Some(i), |r|r.child(div().text_color(rgb(MUTED)).child("Another chat is running")))
                .child(tool(cx,"send",I::ArrowUp,Cmd::Send).bg(rgb(if blocked { LINE } else { ACCENT })).text_color(rgb(0xffffff)))))
            .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child("Sending shares this conversation and all loaded .bl files with the selected provider."));
        col()
            .flex_1()
            .min_h_0()
            .items_center()
            .bg(rgb(BG))
            .child(
                row()
                    .w_full()
                    .flex_shrink_0()
                    .h(px(42.))
                    .px(px(16.))
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(ic(I::MessagesSquare, 16.).text_color(rgb(PURPLE)))
                    .child("Agent chat")
                    .child(space())
                    .child(div().text_color(rgb(MUTED)).child("Context"))
                    .child(
                        tap(cx, "context-file", Cmd::File(group.active))
                            .gap(px(6.))
                            .p(px(5.))
                            .child(ic(I::FileText, 15.))
                            .child(base(&self.project.files[group.active].path).to_owned()),
                    ),
            )
            .child(panel)
    }
    pub(super) fn review(&self, cx: &mut Context<Self>) -> Div {
        let Some(proposal) = self
            .group
            .tabs
            .chat()
            .and_then(|i| self.chats[i].proposal.as_ref())
        else {
            return div();
        };
        let mut patches = col()
            .gap(px(10.))
            .id("diff")
            .overflow_y_scroll()
            .max_h(px(340.));
        for e in &proposal.edits {
            patches = patches.child(
                col().gap(px(4.)).child(e.path.clone()).children(
                    [
                        ("-", 0x3c242f, 0xffabb6, &e.find),
                        ("+", 0x183630, 0x8ce4c2, &e.replace),
                    ]
                    .map(|(sign, bg, fg, text)| {
                        div()
                            .bg(rgb(bg))
                            .text_color(rgb(fg))
                            .p(px(6.))
                            .font_family("JetBrains Mono")
                            .text_size(px(12.))
                            .child(format!("{sign} {text}"))
                    }),
                ),
            );
        }
        let mut content = col().gap(px(12.)).child(patches);
        for e in &proposal.errors {
            content = content.child(div().text_color(rgb(RED)).child(e.clone()));
        }
        if proposal.errors.is_empty() {
            content = content.child(
                div()
                    .text_color(rgb(GREEN))
                    .child("BLKit validation passed"),
            );
        }
        content.child(
            row()
                .gap(px(12.))
                .child(space())
                .child(
                    tap(cx, "reject", Cmd::Resolve(false))
                        .p(px(7.))
                        .child("Discard"),
                )
                .child(primary(
                    cx,
                    "apply",
                    Cmd::Resolve(true),
                    if proposal.errors.is_empty() {
                        "Apply changes"
                    } else {
                        "Apply with errors"
                    },
                )),
        )
    }
}
