use super::*;
use crate::simulation::{Answers, Trace, preview};

#[derive(Clone)]
pub(super) enum Action {
    Open,
    Close,
    Run,
    Restart,
    Replay,
    Step(usize),
    Choose(usize, String),
}

#[derive(Default)]
pub(super) struct Panel {
    pub trace: Trace,
    pub cursor: usize,
    answers: Answers,
    fields: Vec<Entity<InputState>>,
    error: Option<String>,
    scroll: ScrollHandle,
    playback: Option<Task<()>>,
}

impl Panel {
    pub fn pause(&mut self) {
        self.playback = None;
    }
    pub fn position(&self, id: &str) -> Option<usize> {
        self.trace.steps.iter().position(|s| s.node == id)
    }
    pub fn traversed(&self, from: &str, to: &str) -> bool {
        self.trace.steps[..self.trace.steps.len().min(self.cursor + 1)]
            .windows(2)
            .any(|s| s[0].node == from && s[1].node == to)
    }
    fn seek(&mut self, index: usize) {
        self.cursor = index.min(self.trace.steps.len().saturating_sub(1));
        self.scroll.scroll_to_item(self.cursor);
    }
    fn load(&mut self, trace: Trace, w: &mut Window, cx: &mut Context<Studio>) {
        self.error = None;
        self.fields.clear();
        if let Some(req) = &trace.request {
            for f in &req.fields {
                let default = if f.ty == "Number" { "1500" } else { "" };
                let value = self
                    .answers
                    .get(&req.node)
                    .and_then(|a| a.get(&f.key))
                    .or(f.choices.first())
                    .map(String::as_str)
                    .unwrap_or(default);
                self.fields.push(cx.new(|cx| {
                    let mut field = InputState::new(w, cx);
                    field.set_value(value.to_string(), w, cx);
                    field
                }));
            }
        }
        self.trace = trace;
        self.seek(self.trace.steps.len());
    }
}

impl Studio {
    pub(super) fn simulate(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(action, Action::Close) {
            self.group.sim = None;
            self.focus.focus(w, cx);
            return;
        }
        let Some(process) = self.group.idx.processes.get(self.group.process) else {
            return;
        };
        let panel = self.group.sim.get_or_insert_with(Panel::default);
        let playing = panel.playback.take().is_some();
        match action {
            Action::Close => unreachable!(),
            Action::Replay => {
                if playing || panel.trace.steps.len() < 2 {
                    return;
                }
                if panel.cursor + 1 == panel.trace.steps.len() {
                    panel.seek(0);
                }
                // Dropping the panel or selecting a step cancels the timer.
                panel.playback = Some(cx.spawn(async move |this, cx| {
                    loop {
                        platform::delay(1350).await;
                        let more = this.update(cx, |studio, cx| {
                            let Some(sim) = studio.group.sim.as_mut() else {
                                return false;
                            };
                            sim.seek(sim.cursor + 1);
                            cx.notify();
                            if sim.cursor + 1 == sim.trace.steps.len() {
                                sim.pause();
                                return false;
                            }
                            true
                        });
                        if !matches!(more, Ok(true)) {
                            break;
                        }
                    }
                }));
            }
            Action::Step(i) => panel.seek(i),
            Action::Choose(i, value) => {
                if let Some(field) = panel.fields.get(i) {
                    field.update(cx, |s, cx| s.set_value(value, w, cx));
                }
            }
            Action::Open | Action::Run | Action::Restart => {
                self.group.connecting = false;
                self.group.hand = false;
                self.focus.focus(w, cx);
                let mut answers = Answers::new();
                if matches!(action, Action::Run) {
                    let Some(req) = &panel.trace.request else {
                        return;
                    };
                    if !panel.trace.steps.is_empty() {
                        answers = panel.answers.clone();
                    }
                    answers.insert(
                        req.node.clone(),
                        req.fields
                            .iter()
                            .zip(&panel.fields)
                            .map(|(f, v)| (f.key.clone(), v.read(cx).value().to_string()))
                            .collect(),
                    );
                    panel.answers = answers.clone();
                }
                match preview(&self.project, self.group.active, &process.name, &answers) {
                    Ok(trace) => panel.load(trace, w, cx),
                    Err(e) => panel.error = Some(e),
                }
            }
        }
    }

    pub(super) fn simulation_panel(&self, width: f32, cx: &mut Context<Self>) -> Div {
        use self::Action::*;
        use Cmd::Sim;
        let sim = self.group.sim.as_ref().unwrap();
        let trace = &sim.trace;
        let count = trace.steps.len();
        let cursor = sim.cursor;
        let setup = count == 0;
        let pending = trace.request.is_some();
        let mut shell = col()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(PANEL))
            .border_l_1()
            .border_color(rgb(LINE))
            .child(
                row()
                    .h(px(39.))
                    .flex_shrink_0()
                    .px(px(12.))
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(ic(I::Play, 15.).text_color(rgb(GREEN)))
                    .child(heading("SIMULATION"))
                    .child(space())
                    .when(!setup, |d| {
                        d.child(
                            tap(cx, "restart", Sim(Restart))
                                .gap(px(5.))
                                .p(px(5.))
                                .text_color(rgb(MUTED))
                                .child(ic(I::Undo2, 14.))
                                .child("Edit inputs"),
                        )
                    })
                    .child(tool(cx, "stop-sim", I::X, Sim(Close))),
            );
        let mut body = col()
            .id("sim-body")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .p(px(16.))
            .gap(px(15.));
        let process = &self.group.idx.processes[self.group.process].name;
        let status = if setup {
            div().text_color(rgb(MUTED)).child(
                "Try example values against your current edits. This run stays on your device.",
            )
        } else {
            let (title, color) = if pending {
                ("Waiting for input", GOLD)
            } else if trace.outcome == "Completed" {
                ("Completed", GREEN)
            } else {
                (trace.outcome.as_str(), RED)
            };
            row()
                .gap(px(7.))
                .child(div().size(px(7.)).rounded_full().bg(rgb(color)))
                .child(div().text_color(rgb(color)).child(title.to_owned()))
                .child(
                    div()
                        .text_color(rgb(MUTED))
                        .child(format!("·  {count} steps")),
                )
        };
        body = body.child(
            col()
                .gap(px(5.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label(process)),
                )
                .child(status),
        );
        if !setup {
            let mut steps = col()
                .id("sim-steps")
                .track_scroll(&sim.scroll)
                .max_h(px(208.))
                .flex_shrink_0()
                .overflow_y_scroll();
            for (i, step) in trace.steps.iter().enumerate() {
                let color = if cursor == i {
                    PURPLE
                } else if i < cursor {
                    GREEN
                } else {
                    MUTED
                };
                steps = steps.child(
                    tap(cx, format!("step-{i}"), Sim(Step(i)))
                        .rounded_md()
                        .gap(px(9.))
                        .px(px(8.))
                        .h(px(35.))
                        .flex_shrink_0()
                        .when(i == cursor, |r| r.bg(rgb(SELECT)))
                        .child(
                            row()
                                .size(px(20.))
                                .bg(rgb(CONTROL))
                                .rounded_full()
                                .justify_center()
                                .text_size(px(11.))
                                .text_color(rgb(color))
                                .child((i + 1).to_string()),
                        )
                        .child(div().truncate().child(label(&step.node)))
                        .child(space())
                        .child(
                            ic(
                                if pending && i + 1 == count {
                                    I::Clock
                                } else if cursor == i {
                                    I::ChevronRight
                                } else {
                                    I::Check
                                },
                                14.,
                            )
                            .text_color(rgb(color)),
                        ),
                );
            }
            body = body.child(
                col()
                    .flex_shrink_0()
                    .gap(px(6.))
                    .child(
                        row()
                            .gap(px(4.))
                            .child(heading("EXECUTION TRACE"))
                            .child(space())
                            .child(
                                tool(
                                    cx,
                                    "previous-step",
                                    I::ChevronLeft,
                                    Sim(Step(cursor.saturating_sub(1))),
                                )
                                .when(cursor == 0, |d| d.opacity(0.35)),
                            )
                            .child(format!("{} / {count}", cursor + 1))
                            .child(
                                tool(cx, "next-step", I::ChevronRight, Sim(Step(cursor + 1)))
                                    .when(cursor + 1 == count, |d| d.opacity(0.35)),
                            ),
                    )
                    .child(steps),
            );
            let step = &trace.steps[cursor];
            let mut details = col()
                .flex_shrink_0()
                .gap(px(9.))
                .p(px(13.))
                .rounded_lg()
                .bg(rgb(BG))
                .child(
                    div()
                        .text_color(rgb(PURPLE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(step.node.clone()),
                );
            for (heading_text, values) in [
                (
                    if !pending && cursor + 1 == count {
                        "RESULT"
                    } else {
                        "INPUTS"
                    },
                    &step.inputs,
                ),
                ("OUTPUTS", &step.outputs),
            ] {
                if !values.is_empty() {
                    details = details.child(heading(heading_text));
                    for (key, value) in values {
                        details = details.child(
                            row()
                                .gap(px(8.))
                                .child(key.clone())
                                .child(space())
                                .child(div().text_color(rgb(GREEN)).child(value.clone())),
                        );
                    }
                }
            }
            for note in &step.notes {
                details = details.child(div().text_color(rgb(MUTED)).child(note.clone()));
            }
            if let Some(next) = trace.steps.get(cursor + 1) {
                if let Some(edge) = self
                    .group
                    .idx
                    .edges
                    .iter()
                    .find(|e| e.from == step.node && e.to == next.node)
                    && !edge.suffix.is_empty()
                {
                    details = details.child(div().text_color(rgb(GOLD)).child(edge.suffix.clone()));
                }
                details = details.child(
                    row()
                        .gap(px(6.))
                        .child(ic(I::ArrowRight, 14.))
                        .child(label(&next.node)),
                );
            } else if !pending && step.inputs.is_empty() {
                details = details.child(trace.outcome.clone());
            }
            body = body.child(details);
        }
        if let Some(req) = &trace.request {
            let mut form = col().flex_shrink_0().gap(px(12.)).child(heading(if setup {
                "START INPUTS"
            } else {
                "HUMAN INPUT"
            }));
            if !req.prompt.is_empty() {
                form = form.child(req.prompt.clone());
            }
            if req.fields.is_empty() {
                form = form.child("No values required.");
            }
            for (i, (f, state)) in req.fields.iter().zip(&sim.fields).enumerate() {
                let mut field = col().gap(px(5.)).child(
                    row().gap(px(8.)).child(f.key.clone()).child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(MUTED))
                            .child(f.ty.clone()),
                    ),
                );
                if f.choices.is_empty() {
                    field = field.child(Input::new(state).text_size(px(13.)));
                } else {
                    let mut choices = row().flex_wrap().gap(px(5.));
                    for (j, value) in f.choices.iter().enumerate() {
                        let active = state.read(cx).value().as_ref() == value;
                        choices = choices.child(
                            tap(cx, format!("choice-{i}-{j}"), Sim(Choose(i, value.clone())))
                                .rounded_md()
                                .h(px(30.))
                                .px(px(14.))
                                .border_1()
                                .border_color(rgb(if active { PURPLE } else { LINE }))
                                .bg(rgb(if active { SELECT } else { CONTROL }))
                                .child(value.clone()),
                        );
                    }
                    field = field.child(choices);
                }
                form = form.child(field);
            }
            body = body.child(form);
        }
        if let Some(e) = &sim.error {
            body = body.child(div().text_color(rgb(RED)).child(e.clone()));
        }
        shell = shell.child(body);
        if pending || !setup {
            let (cmd, title) = if setup {
                (Run, "Run simulation")
            } else if pending {
                (Run, "Continue run")
            } else {
                (
                    Replay,
                    if sim.playback.is_some() {
                        "Pause replay"
                    } else if cursor + 1 < count {
                        "Play from here"
                    } else {
                        "Replay from start"
                    },
                )
            };
            shell = shell.child(
                div()
                    .p(px(14.))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .flex_shrink_0()
                    .child(
                        primary(cx, "run-sim", Sim(cmd), title)
                            .justify_center()
                            .h(px(34.)),
                    ),
            );
        }
        shell
    }
}
