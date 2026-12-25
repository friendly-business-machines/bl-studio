use super::*;

#[derive(Default)]
pub(super) struct Git {
    pub status: GitStatus,
    pub originals: HashMap<String, String>,
    pub error: String,
    pub busy: bool,
    pub opening: bool,
}
impl Git {
    pub fn connected(&self) -> bool {
        !self.status.workspace.is_empty()
    }
    pub fn dirty(&self, file: &File) -> bool {
        self.connected() && self.originals.get(&file.path) != Some(&file.text)
    }
    pub fn diff(&self) -> impl IntoElement {
        let diff = self.status.diff.as_deref().unwrap_or_default();
        col()
            .id("git-diff")
            .max_h(px(440.))
            .overflow_y_scroll()
            .font_family("JetBrains Mono")
            .text_size(px(12.))
            .children(diff.lines().map(|line| {
                let (bg, fg) = match line.as_bytes().first() {
                    Some(b'+') => (0x183630, 0x8ce4c2),
                    Some(b'-') => (0x3c242f, 0xffabb6),
                    Some(b'@') => (0x292945, PURPLE),
                    _ => (BG, FG),
                };
                div()
                    .flex_shrink_0()
                    .px(px(6.))
                    .bg(rgb(bg))
                    .text_color(rgb(fg))
                    .child(line.to_owned())
            }))
    }
}

impl Studio {
    pub(super) fn git_action(&mut self, action: GitAction, w: &mut Window, cx: &mut Context<Self>) {
        if self.git.busy {
            self.message = "Another project operation is in progress. Try again.".into();
            return;
        }
        let opening = matches!(action, GitAction::Open(_) | GitAction::Import { .. });
        if opening
            && (!self.chats.is_empty() || self.project.files.iter().any(|f| self.git.dirty(f)))
            && !browser::window()
                .confirm_with_message(
                    "Switch projects and discard unsaved changes and chat history?",
                )
                .unwrap_or(false)
        {
            return;
        }
        self.git.opening = opening;
        self.git.error.clear();
        self.git.busy = true;
        let req = GitRequest {
            workspace: self.git.status.workspace.clone(),
            action: action.clone(),
        };
        let generation = self.generation;
        cx.spawn_in(w, async move |this, cx| {
            let result = browser::post::<GitStatus>("/git", req).await;
            let _ = cx.update(|w, cx| {
                this.update(cx, |s, cx| {
                    if s.generation != generation {
                        return;
                    }
                    s.git.busy = false;
                    s.git.opening = false;
                    match result {
                        Err(error) => {
                            s.section = Section::Control;
                            s.left = true;
                            s.git.error = error;
                        }
                        Ok(mut status) => {
                            match action {
                                GitAction::Open(_) | GitAction::Import { .. } => {
                                    s.project = Project {
                                        name: status.name.clone(),
                                        files: std::mem::take(&mut status.files)
                                            .into_iter()
                                            .map(|(path, text)| File { path, text })
                                            .collect(),
                                    };
                                    s.open_project(w, cx);
                                    s.git.originals = s
                                        .project
                                        .files
                                        .iter()
                                        .map(|f| (f.path.clone(), f.text.clone()))
                                        .collect();
                                    s.message = "Server workspace".into();
                                }
                                GitAction::Save { path, text, .. } => {
                                    s.git.originals.insert(path.clone(), text);
                                    s.message = format!("Saved {path} on server");
                                }
                                GitAction::Diff { .. } => s.popup = Some(Popup::Diff),
                                GitAction::Commit { .. } => {
                                    s.commit.update(cx, |state, cx| state.set_value("", w, cx));
                                    s.message = "Committed staged changes".into();
                                }
                                _ => {}
                            }
                            s.git.status = status;
                        }
                    }
                    cx.notify();
                })
            });
        })
        .detach();
    }
    pub(super) fn source_control(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let status = &self.git.status;
        let mut panel = col()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                row()
                    .h(px(39.))
                    .px(px(13.))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(heading("SOURCE CONTROL"))
                    .child(space())
                    .when(self.git.connected(), |r| {
                        r.child(
                            tap(cx, "refresh-git", Cmd::Git(GitAction::Status))
                                .text_size(px(12.))
                                .p(px(5.))
                                .child("Refresh"),
                        )
                    }),
            );
        if self.git.busy {
            panel = panel.child(div().p(px(10.)).text_color(rgb(PURPLE)).child("Working…"));
        }
        if !self.git.error.is_empty() {
            panel = panel.child(
                div()
                    .p(px(10.))
                    .text_color(rgb(RED))
                    .child(self.git.error.clone()),
            );
        }
        let dirty = self
            .project
            .files
            .iter()
            .enumerate()
            .filter(|(_, f)| self.git.dirty(f))
            .collect::<Vec<_>>();
        let mut list = col().id("scm-list").flex_1().min_h_0().overflow_y_scroll();
        if !dirty.is_empty() {
            list = list.child(group("UNSAVED", dirty.len()));
            for (i, file) in dirty {
                list = list.child(
                    row()
                        .pl(px(13.))
                        .pr(px(6.))
                        .h(px(30.))
                        .flex_shrink_0()
                        .child(
                            tap(cx, format!("modified-{i}"), Cmd::File(i))
                                .min_w_0()
                                .flex_1()
                                .child(div().truncate().child(file.path.clone())),
                        )
                        .child(tool(cx, format!("write-{i}"), I::Save, Cmd::SaveFile(i))),
                );
            }
        }
        for staged in [true, false] {
            let changes = status
                .changes
                .iter()
                .filter_map(|c| {
                    let code = if staged { c.staged } else { c.unstaged };
                    (code != ' ').then_some((&c.path, code))
                })
                .collect::<Vec<_>>();
            if changes.is_empty() {
                continue;
            }
            list = list.child(group(
                if staged { "STAGED CHANGES" } else { "CHANGES" },
                changes.len(),
            ));
            for (n, (path, code)) in changes.into_iter().enumerate() {
                let color = match code {
                    'A' | '?' => GREEN,
                    'D' => RED,
                    _ => GOLD,
                };
                list = list.child(
                    row()
                        .pl(px(13.))
                        .pr(px(6.))
                        .gap(px(6.))
                        .h(px(31.))
                        .flex_shrink_0()
                        .child(
                            tap(
                                cx,
                                format!("diff-{staged}-{n}"),
                                Cmd::Git(GitAction::Diff {
                                    path: path.clone(),
                                    staged,
                                }),
                            )
                            .min_w_0()
                            .flex_1()
                            .h_full()
                            .gap(px(7.))
                            .child(ic(I::FileText, 14.))
                            .child(div().min_w_0().truncate().child(path.clone())),
                        )
                        .child(div().text_color(rgb(color)).child(code.to_string()))
                        .child(tool(
                            cx,
                            format!("stage-{staged}-{n}"),
                            if staged { I::Minus } else { I::Plus },
                            Cmd::Git(GitAction::Stage {
                                path: path.clone(),
                                unstage: staged,
                            }),
                        )),
                );
            }
        }
        if status.changes.is_empty() {
            list = list.child(
                div()
                    .p(px(14.))
                    .text_color(rgb(MUTED))
                    .child("No changes on server"),
            );
        }
        panel
            .child(
                col()
                    .p(px(12.))
                    .gap(px(10.))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(ic(I::GitBranch, 16.).text_color(rgb(PURPLE)))
                            .child(div().truncate().child(status.branch.clone())),
                    )
                    .child(Input::new(&self.commit))
                    .child(
                        primary(cx, "commit", Cmd::Commit, "Commit staged")
                            .justify_center()
                            .when(status.index.is_empty(), |d| d.opacity(0.55)),
                    ),
            )
            .child(list)
            .child(
                tap(cx, "git-projects", Cmd::Menu(Popup::Projects))
                    .p(px(12.))
                    .text_color(rgb(MUTED))
                    .child("Open project…"),
            )
    }
}

fn group(title: &'static str, count: usize) -> Div {
    row()
        .border_t_1()
        .border_color(rgb(LINE))
        .h(px(34.))
        .flex_shrink_0()
        .px(px(12.))
        .gap(px(7.))
        .child(ic(I::ChevronDown, 14.))
        .child(heading(title))
        .child(space())
        .child(count.to_string())
}
