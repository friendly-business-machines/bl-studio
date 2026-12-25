use super::*;

pub(super) enum Drag {
    Pan(Point<Pixels>),
    Move(String, Point<Pixels>),
    Resize(f32),
    Divider {
        divider: usize,
        horizontal: bool,
        origin: f32,
        ratio: f32,
        extent: f32,
    },
}
type XY = (f32, f32);
struct Route {
    points: Vec<XY>,
    selected: bool,
    taken: bool,
    muted: bool,
}
impl Route {
    fn paint(&self, origin: Point<Pixels>, window: &mut Window) {
        let p = |(x, y): XY| origin + point(px(x), px(y));
        let color = rgb(if self.taken {
            GREEN
        } else if self.muted {
            0x454859
        } else if self.selected {
            PURPLE
        } else {
            0x989fb3
        });
        let mut path = PathBuilder::stroke(px(if self.taken {
            3.
        } else if self.selected {
            2.6
        } else {
            1.6
        }));
        path.move_to(p(self.points[0]));
        for corner in self.points.windows(3) {
            let (x, y) = corner[1];
            let near = |(u, v): XY| (x + (u - x).clamp(-8., 8.), y + (v - y).clamp(-8., 8.));
            path.line_to(p(near(corner[0])));
            path.curve_to(p(near(corner[2])), p((x, y)));
        }
        let (x, y) = *self.points.last().unwrap();
        let (a, b) = self.points[self.points.len() - 2];
        path.line_to(p((x, y)));
        if let Ok(line) = path.build() {
            window.paint_path(line, color);
        }
        let angle = (y - b).atan2(x - a);
        let (s, c) = angle.sin_cos();
        let mut arrow = PathBuilder::fill();
        arrow.move_to(p((x, y)));
        arrow.line_to(p((x - 9. * c + 4. * s, y - 9. * s - 4. * c)));
        arrow.line_to(p((x - 9. * c - 4. * s, y - 9. * s + 4. * c)));
        arrow.close();
        if let Ok(triangle) = arrow.build() {
            window.paint_path(triangle, color);
        }
    }
}
fn radius(icon: I) -> XY {
    match icon {
        I::Circle => (23., 23.),
        I::Diamond => (29., 29.),
        _ => (72., 40.),
    }
}
fn route(a: XY, b: XY, source: I, target: I, z: f32) -> Vec<XY> {
    let (x, y) = a;
    let (u, v) = b;
    let (wa, ha) = radius(source);
    let (wb, hb) = radius(target);
    let l = x + wa * z;
    let r = u - wb * z - 3.;
    let m = (l + r) / 2.;
    if u <= x {
        let top = y.min(v) - 76. * z;
        vec![(x, y - ha * z), (x, top), (u, top), (u, v - hb * z - 3.)]
    } else if (v - y).abs() < 1. {
        vec![(l, y), (r, y)]
    } else if source == I::Diamond && (v - y).abs() > ha * z {
        vec![(x, y + (v - y).signum() * ha * z), (x, v), (r, v)]
    } else if target == I::Circle && v - y > hb * z {
        vec![(l, y), (u, y), (u, v - hb * z - 3.)]
    } else {
        vec![(l, y), (m, y), (m, v), (r, v)]
    }
}
impl Studio {
    pub(super) fn moving(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        if e.pressed_button.is_none() {
            self.drag = None;
            return;
        }
        match &self.drag {
            Some(Drag::Move(id, start)) => {
                self.group.positions.insert(id.clone(), e.position - *start);
            }
            Some(Drag::Pan(start)) => self.group.pan = e.position - *start,
            Some(Drag::Resize(y)) => self.group.bottom = (y - f32::from(e.position.y)).max(125.),
            Some(Drag::Divider {
                divider,
                horizontal,
                origin,
                ratio,
                extent,
            }) => {
                let at = f32::from(if *horizontal {
                    e.position.x
                } else {
                    e.position.y
                });
                self.layout.resize(*divider, ratio + (at - origin) / extent);
            }
            None => return,
        }
        cx.notify();
    }
    pub(super) fn diagram(
        &self,
        g: &Group,
        width: f32,
        height: f32,
        bottom: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let group_id = g.id;
        let sim = g.sim.as_ref();
        let layout = g.idx.layout();
        let z = ((width - 94.) / layout.width as f32)
            .min((height - 112.) / layout.height as f32)
            .clamp(0.15, 1.13)
            * g.zoom;
        let pan = g.pan;
        let mut area = div()
            .relative()
            .w_full()
            .h(px(height.max(0.)))
            .overflow_hidden()
            .bg(rgb(BG))
            .on_scroll(cx.listener(move |s, e: &ScrollEvent, _, cx| {
                let g = if s.group.id == group_id {
                    &mut s.group
                } else {
                    s.others.get_mut(&group_id).unwrap()
                };
                g.zoom = (g.zoom + f32::from(e.delta.pixel_delta(px(20.)).y).signum() * 0.1)
                    .clamp(0.25, 3.);
                cx.notify();
            }));
        let pos = |id: &str| {
            let pos = layout.positions[id];
            let offset = g.positions.get(id).copied().unwrap_or_default() + pan;
            (
                width * 0.5 + (pos.x - layout.width * 0.5) as f32 * z + f32::from(offset.x),
                height * 0.5 + pos.y as f32 * z + f32::from(offset.y),
            )
        };
        let node_kind = |id: &str| kind(g.idx.node(id).map(|b| b.kind.as_str()).unwrap_or(""));
        let mut routes = vec![];
        let mut hits = vec![];
        for (i, e) in g.idx.edges.iter().enumerate() {
            let points = route(
                pos(&e.from),
                pos(&e.to),
                node_kind(&e.from).0,
                node_kind(&e.to).0,
                z,
            );
            let taken = sim.is_some_and(|s| s.traversed(&e.from, &e.to));
            let edge_cmd = if let Some(s) = sim {
                Cmd::Sim(sim::Action::Step(s.position(&e.from).unwrap_or(s.cursor)))
            } else {
                Cmd::Edge(i)
            };
            for (j, line) in points.windows(2).enumerate() {
                let [(x, y), (u, v)] = [line[0], line[1]];
                hits.push(
                    clickable(cx, format!("flow-{i}-{j}"), edge_cmd.clone())
                        .absolute()
                        .left(px(x.min(u) - 5.))
                        .top(px(y.min(v) - 5.))
                        .w(px((u - x).abs() + 10.))
                        .h(px((v - y).abs() + 10.))
                        .hover(|d| d.bg(rgba(0xb198ff30))),
                );
            }
            if !e.suffix.is_empty() {
                let [(x, y), (u, _)] = [points[points.len() - 2], points[points.len() - 1]];
                let text = match e.suffix.as_str() {
                    "else" => "No",
                    s if s.starts_with("when ")
                        && g.idx.edges.iter().filter(|a| a.from == e.from).count() == 2 =>
                    {
                        "Yes"
                    }
                    s => s.strip_prefix("when ").unwrap_or(s),
                };
                hits.push(
                    tap(cx, format!("label-{i}"), edge_cmd)
                        .absolute()
                        .left(px((x + u) / 2. - 40.))
                        .top(px(y - 24.))
                        .w(px(80.))
                        .justify_center()
                        .text_size(px(12.))
                        .text_color(rgb(if taken { GREEN } else { MUTED }))
                        .child(div().truncate().child(text.to_owned())),
                );
            }
            routes.push(Route {
                points,
                selected: g.edge == Some(i),
                taken,
                muted: sim.is_some_and(|s| !s.trace.steps.is_empty()),
            });
        }
        area = area
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, e: &MouseDownEvent, _, _| {
                            s.drag = Some(Drag::Pan(e.position - s.group.pan))
                        }),
                    )
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, w, _| {
                                for y in (8..height as usize).step_by(20) {
                                    for x in (8..width as usize).step_by(20) {
                                        w.paint_quad(fill(
                                            Bounds::new(
                                                bounds.origin + point(px(x as f32), px(y as f32)),
                                                size(px(2.), px(2.)),
                                            ),
                                            rgb(0x30313d),
                                        ));
                                    }
                                }
                                for line in routes {
                                    line.paint(bounds.origin, w);
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .children(hits);
        for id in layout.positions.keys() {
            let (x, y) = pos(id);
            let (icon, color) = node_kind(id);
            let (a, b) = radius(icon);
            let step = sim.and_then(|s| s.position(id));
            let selected = sim.map_or(*id == g.selected, |s| step == Some(s.cursor));
            let visited = sim.is_some_and(|s| step.is_some_and(|i| i < s.cursor));
            let faded = sim.is_some_and(|s| !s.trace.steps.is_empty() && step.is_none());
            let key = id.clone();
            let mut node = row()
                .absolute()
                .left(px(x - a * z))
                .top(px(y - b * z))
                .w(px(2. * a * z))
                .h(px(2. * b * z))
                .justify_center()
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                        if s.group.sim.is_some() {
                            if let Some(i) = step {
                                s.run(Cmd::Sim(sim::Action::Step(i)), w, cx);
                            }
                            return;
                        }
                        if s.group.hand {
                            s.drag = Some(Drag::Pan(e.position - s.group.pan));
                            return;
                        }
                        let offset = s.group.positions.get(&key).copied().unwrap_or_default();
                        s.drag = Some(Drag::Move(key.clone(), e.position - offset));
                        s.run(Cmd::Node(key.clone()), w, cx);
                    }),
                );
            let stroke = if selected {
                PURPLE
            } else if visited {
                GREEN
            } else {
                color
            };
            if matches!(icon, I::Diamond | I::Circle) {
                if icon == I::Diamond {
                    node = node
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, _, w, _| {
                                    let p = |x: f32, y: f32| {
                                        bounds.origin + point(px(x * z), px(y * z))
                                    };
                                    for (mut path, c) in [
                                        (PathBuilder::fill(), 0x3c2f1f),
                                        (PathBuilder::stroke(px(2.)), stroke),
                                    ] {
                                        path.move_to(p(29., 0.));
                                        path.line_to(p(58., 29.));
                                        path.line_to(p(29., 58.));
                                        path.line_to(p(0., 29.));
                                        path.close();
                                        if let Ok(path) = path.build() {
                                            w.paint_path(path, rgb(c));
                                        }
                                    }
                                },
                            )
                            .absolute()
                            .size_full(),
                        )
                        .child(ic(I::X, 24. * z).text_color(rgb(color)));
                } else {
                    node = node
                        .rounded_full()
                        .border(px(if color == GREEN { 2.3 } else { 3.4 }))
                        .border_color(rgb(stroke))
                        .bg(rgb(if color == GREEN { 0x17332f } else { 0x391e2b }))
                        .child(
                            ic(if color == GREEN { I::Play } else { I::Square }, 20. * z)
                                .text_color(rgb(color)),
                        );
                }
                node = node.child(
                    row()
                        .absolute()
                        .top(px((2. * b + 8.) * z))
                        .w(px(142. * z))
                        .justify_center()
                        .child(
                            div()
                                .bg(rgb(BG))
                                .text_size(px(14. * z))
                                .line_height(px(17. * z))
                                .truncate()
                                .child(label(id)),
                        ),
                );
            } else {
                node = node
                    .rounded(px(9. * z))
                    .border(px(if selected { 2.4 } else { 1.4 }))
                    .border_color(rgb(stroke))
                    .bg(rgb(if selected {
                        0x322a53
                    } else if color == BLUE {
                        0x1c293a
                    } else {
                        0x27243b
                    }))
                    .child(
                        div()
                            .absolute()
                            .left(px(11. * z))
                            .top(px(9. * z))
                            .child(ic(icon, 20. * z).text_color(rgb(color))),
                    )
                    .child(
                        div()
                            .mt(px(17. * z))
                            .mx(px(5. * z))
                            .text_size(px(14. * z))
                            .truncate()
                            .child(label(id)),
                    );
            }
            if let Some(i) = step {
                node = node.child(
                    row()
                        .absolute()
                        .top(px(-13.))
                        .right(px(-9.))
                        .size(px(22.))
                        .rounded_full()
                        .justify_center()
                        .bg(rgb(if selected {
                            PURPLE
                        } else if visited {
                            GREEN
                        } else {
                            MUTED
                        }))
                        .text_color(rgb(BG))
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .child((i + 1).to_string()),
                );
            } else if faded {
                node = node.opacity(0.38);
            } else if selected {
                for xx in [0., 2. * a * z] {
                    for yy in [0., 2. * b * z] {
                        node = node.child(
                            div()
                                .absolute()
                                .left(px(xx - 4.))
                                .top(px(yy - 4.))
                                .size(px(7.))
                                .rounded(px(1.))
                                .border_1()
                                .border_color(rgb(PURPLE))
                                .bg(rgb(BG)),
                        );
                    }
                }
            }
            area = area.child(node);
        }
        let group = || {
            row()
                .absolute()
                .p(px(4.))
                .gap(px(2.))
                .bg(rgb(CONTROL))
                .border_1()
                .border_color(rgb(0x414352))
                .rounded_lg()
                .shadow_sm()
        };
        area = area
            .when(sim.is_none(), |d| {
                d.child(
                    group()
                        .left(px(16.))
                        .top(px(16.))
                        .child(
                            tool(cx, "select", I::MousePointer2, Cmd::Hand(false))
                                .when(!g.hand && !g.connecting, |d| d.bg(rgb(SELECT))),
                        )
                        .child(
                            tool(cx, "pan", I::Hand, Cmd::Hand(true))
                                .when(g.hand, |d| d.bg(rgb(SELECT))),
                        )
                        .child(tool(cx, "insert", I::Plus, Cmd::Menu(Popup::Insert)))
                        .child(
                            tool(cx, "connect", I::Link, Cmd::Connect)
                                .when(g.connecting, |d| d.bg(rgb(SELECT))),
                        )
                        .child(tool(cx, "layout", I::Network, Cmd::Layout))
                        .child(tool(cx, "undo", I::Undo2, Cmd::Undo(false)))
                        .child(tool(cx, "redo", I::Redo2, Cmd::Undo(true))),
                )
            })
            .child(
                group()
                    .bottom(px(16.))
                    .left(px(16.))
                    .child(tool(cx, "out", I::Minus, Cmd::Zoom(-0.1)))
                    .child(
                        tap(cx, "percent", Cmd::Fit)
                            .w(px(44.))
                            .justify_center()
                            .text_size(px(12.))
                            .child(format!("{:.0}%", g.zoom * 100.)),
                    )
                    .child(tool(cx, "in", I::Plus, Cmd::Zoom(0.1)))
                    .child(tool(cx, "fit", I::Maximize, Cmd::Fit)),
            )
            .when(sim.is_none(), |d| {
                d.child(group().bottom(px(16.)).right(px(16.)).child(tool(
                    cx,
                    "toggle",
                    I::PanelBottom,
                    Cmd::Diagram,
                )))
            });

        if sim.is_none() && g.pane == Pane::Split {
            area = area.child(
                div()
                    .absolute()
                    .bottom_0()
                    .h(px(6.))
                    .w_full()
                    .cursor_row_resize()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |s, e: &MouseDownEvent, _, _| {
                            s.drag = Some(Drag::Resize(f32::from(e.position.y) + bottom));
                        }),
                    ),
            );
        }
        area
    }
}
