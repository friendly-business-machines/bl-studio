use super::*;
use crate::revision::Revision;

#[derive(Default)]
pub(super) struct Jobs {
    list: JobList,
    expanded: Option<u64>,
    pub error: String,
    busy: bool,
    polling: bool,
}

fn name(kind: JobKind) -> &'static str {
    match kind {
        JobKind::Tests => "Project tests",
        JobKind::Transpile => "Transpile to Rust",
        JobKind::Compile => "Compile library",
    }
}

impl Jobs {
    pub fn active(&self) -> usize {
        self.list.jobs.iter().filter(|j| j.phase.active()).count()
    }
}
impl Studio {
    pub(super) fn job_action(&mut self, action: JobAction, w: &mut Window, cx: &mut Context<Self>) {
        self.section = Section::Jobs;
        self.left = true;
        if self.jobs.busy {
            return;
        }
        if matches!(action, JobAction::Start(_)) {
            if let Err(e) = self.project.revision() {
                self.jobs.error = e;
                return;
            }
            if self.project.files.iter().any(|f| self.git.dirty(f)) {
                self.jobs.error =
                    "Save your changes in Source Control before starting a job.".into();
                return;
            }
        }
        #[cfg(feature = "desktop")]
        if !platform::allow_job(&action, platform::confirm) {
            return;
        }
        let generation = self.generation;
        self.jobs.error.clear();
        self.jobs.busy = true;
        let req = JobRequest {
            workspace: self.git.status.workspace.clone(),
            action: action.clone(),
        };
        cx.spawn_in(w, async move |this, cx| {
            let response = platform::jobs(req).await;
            let _ = cx.update(|w, cx| {
                this.update(cx, |s, cx| {
                    if generation != s.generation {
                        return;
                    }
                    s.jobs.busy = false;
                    match response {
                        Err(e) => s.jobs.error = e,
                        Ok(mut list) => {
                            if let JobAction::Download(id) = action {
                                let project = Project {
                                    name: s.project.name.clone(),
                                    files: std::mem::take(&mut list.files)
                                        .into_iter()
                                        .map(|(path, text)| File { path, text })
                                        .collect(),
                                };
                                if project.files.is_empty()
                                    || !project.archive().is_ok_and(|d| {
                                        platform::download(
                                            &format!("{}-rust-{id}.zip", project.name),
                                            &d,
                                        )
                                    })
                                {
                                    s.jobs.error = "Could not download generated sources.".into();
                                }
                            }
                            if matches!(action, JobAction::Start(_)) {
                                s.jobs.expanded = list.jobs.first().map(|j| j.id);
                            }
                            s.jobs.list = list;
                            if s.jobs.active() > 0 && !s.jobs.polling {
                                s.jobs.polling = true;
                                cx.spawn_in(w, async move |this, cx| {
                                    platform::delay(900).await;
                                    let _ = cx.update(|w, cx| {
                                        this.update(cx, |s, cx| {
                                            if s.generation == generation {
                                                s.jobs.polling = false;
                                                if s.jobs.active() > 0 {
                                                    let (section, left) = (s.section, s.left);
                                                    s.job_action(JobAction::List, w, cx);
                                                    s.section = section;
                                                    s.left = left;
                                                }
                                            }
                                        })
                                    });
                                })
                                .detach();
                            }
                        }
                    }
                    cx.notify();
                })
            });
        })
        .detach();
    }
    pub(super) fn job_toggle(&mut self, id: u64) {
        self.jobs.expanded = (self.jobs.expanded != Some(id)).then_some(id);
    }
    pub(super) fn job_panel(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let list = &self.jobs.list;
        let rev = self
            .project
            .revision()
            .map_or("Unsupported", Revision::short);
        let mut actions = col().px(px(12.)).py(px(10.)).gap(px(6.)).child(
            tap(cx, "revision", Cmd::Menu(Popup::Revision))
                .px(px(6.))
                .h(px(32.))
                .gap(px(6.))
                .child(ic(I::GitBranch, 15.).text_color(rgb(PURPLE)))
                .child(format!("BLKit  ·  {rev}"))
                .child(space())
                .child(ic(I::ChevronDown, 14.)),
        );
        for kind in [JobKind::Tests, JobKind::Transpile, JobKind::Compile] {
            let enabled = kind != JobKind::Compile || list.compiler;
            let button = row()
                .id(format!("run-{kind:?}"))
                .h(px(32.))
                .px(px(9.))
                .gap(px(8.))
                .bg(rgb(CONTROL))
                .rounded_md()
                .child(ic(I::Play, 14.).text_color(rgb(GREEN)))
                .child(name(kind));
            actions = actions.child(if enabled {
                button
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(SELECT)))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.run(Cmd::Jobs(JobAction::Start(kind)), w, cx)
                    }))
            } else {
                button
                    .opacity(0.55)
                    .child(space())
                    .child(
                        div()
                            .text_size(px(11.))
                            .child(if cfg!(feature = "desktop") {
                                "Rust unavailable"
                            } else {
                                "No runner"
                            }),
                    )
            });
        }
        #[cfg(feature = "desktop")]
        if !list.compiler {
            actions = actions.child(
                tap(cx, "setup-rust", Cmd::Tools(false))
                    .text_color(rgb(PURPLE))
                    .child("Set up desktop tools…"),
            );
        }
        if !self.jobs.error.is_empty() {
            actions = actions.child(div().text_color(rgb(RED)).child(self.jobs.error.clone()));
        }
        let mut entries = col().id("job-list").min_h_0().flex_1().overflow_y_scroll();
        for j in &list.jobs {
            let (color, icon) = match j.phase {
                Phase::Passed => (GREEN, I::CircleCheck),
                Phase::Failed => (RED, I::CircleAlert),
                Phase::Running => (BLUE, I::Play),
                Phase::Queued => (GOLD, I::Clock),
                Phase::Cancelled => (MUTED, I::X),
            };
            let expanded = self.jobs.expanded == Some(j.id);
            let mut item = col()
                .flex_shrink_0()
                .border_b_1()
                .border_color(rgb(LINE))
                .pb(px(8.))
                .child(
                    tap(cx, format!("job-{}", j.id), Cmd::ToggleJob(j.id))
                        .gap(px(8.))
                        .h(px(34.))
                        .px(px(13.))
                        .child(ic(icon, 15.).text_color(rgb(color)))
                        .child(name(j.kind))
                        .child(space())
                        .child(div().text_color(rgb(MUTED)).child(format!("#{}", j.id)))
                        .child(ic(
                            if expanded {
                                I::ChevronDown
                            } else {
                                I::ChevronRight
                            },
                            13.,
                        )),
                )
                .child(
                    row()
                        .pl(px(36.))
                        .pr(px(12.))
                        .text_size(px(12.))
                        .gap(px(8.))
                        .child(div().text_color(rgb(color)).child(format!("{:?}", j.phase)))
                        .child(
                            div()
                                .text_color(rgb(MUTED))
                                .child(format!("{:.2}s", j.elapsed_ms as f64 / 1000.)),
                        )
                        .child(space())
                        .child(
                            tap(
                                cx,
                                format!("action-{}", j.id),
                                Cmd::Jobs(if j.phase.active() {
                                    JobAction::Cancel(j.id)
                                } else {
                                    JobAction::Start(j.kind)
                                }),
                            )
                            .p(px(4.))
                            .text_color(rgb(PURPLE))
                            .child(if j.phase.active() {
                                "Cancel"
                            } else {
                                "Run again"
                            }),
                        ),
                );
            if expanded {
                item = item.child(
                    div()
                        .mx(px(12.))
                        .mt(px(7.))
                        .p(px(8.))
                        .font_family("JetBrains Mono")
                        .bg(rgb(BG))
                        .rounded_md()
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .child(j.log.clone()),
                );
                if j.artifact {
                    item = item.child(
                        tap(
                            cx,
                            format!("artifact-{}", j.id),
                            Cmd::Jobs(JobAction::Download(j.id)),
                        )
                        .mx(px(12.))
                        .mt(px(7.))
                        .p(px(5.))
                        .gap(px(6.))
                        .text_color(rgb(PURPLE))
                        .child(ic(I::Download, 15.))
                        .child("Download Rust ZIP"),
                    );
                }
            }
            entries = entries.child(item);
        }
        if list.jobs.is_empty() {
            entries = entries.child(
                div()
                    .p(px(14.))
                    .text_color(rgb(MUTED))
                    .child("No jobs for this project yet."),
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
                    .h(px(39.))
                    .px(px(13.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(heading("JOBS"))
                    .child(space())
                    .child(
                        tap(cx, "jobs-refresh", Cmd::Jobs(JobAction::List))
                            .text_size(px(12.))
                            .p(px(5.))
                            .child("Refresh"),
                    ),
            )
            .child(actions)
            .child(
                row()
                    .border_y_1()
                    .border_color(rgb(LINE))
                    .h(px(36.))
                    .px(px(12.))
                    .child(heading(format!("QUEUE  ·  {} ACTIVE", self.jobs.active())))
                    .child(space())
                    .child(
                        tap(cx, "jobs-clear", Cmd::Jobs(JobAction::Clear))
                            .text_size(px(11.))
                            .text_color(rgb(MUTED))
                            .p(px(4.))
                            .child("Clear finished"),
                    ),
            )
            .child(entries)
    }
}
