use super::*;
use std::fmt::Write;

fn radius(key: &str) -> (f64, f64) {
    match key {
        "start" | "end" => (23., 23.),
        "gateway" => (29., 29.),
        _ => (72., 40.),
    }
}

fn draw_node(id: &str, key: &str, p: Point, selected: bool) -> String {
    let (w, h) = radius(key);
    let title = label(id);
    let shape=match key{
        "start"=>r#"<circle r="22"/><path class="solid" d="M-5-9 9 0-5 9Z"/>"#.into(),
        "end"=>r#"<circle r="21" stroke-width="3.5"/><rect class="solid" x="-7" y="-7" width="14" height="14" rx="2"/>"#.into(),
        "gateway"=>r#"<path d="M0-29 29 0 0 29-29 0Z"/><path stroke-width="3.4" stroke-linecap="round" d="M-7-7 7 7M-7 7 7-7"/>"#.into(),
        _=>format!(r#"<rect x="-72" y="-40" width="144" height="80" rx="9"/><g transform="translate(-60 -30) scale(.83)" class="glyph">{}</g>"#,icon(key))
    };
    let mut handles = String::new();
    if selected {
        for x in [-w, w] {
            for y in [-h, h] {
                write!(
                    handles,
                    r#"<rect class="handle" x="{}" y="{}" width="7" height="7" rx="1.5"/>"#,
                    x - 3.5,
                    y - 3.5
                )
                .unwrap();
            }
        }
    }
    let y = if h == 40. { 13. } else { h + 25. };
    let lines = if title.len() > 17 {
        let split = title
            .match_indices(' ')
            .min_by_key(|(i, _)| i.abs_diff(title.len() / 2))
            .map(|(i, _)| i);
        if let Some(i) = split {
            vec![&title[..i], &title[i + 1..]]
        } else {
            vec![title.as_str()]
        }
    } else {
        vec![title.as_str()]
    };
    let mut text = String::new();
    for (i, line) in lines.iter().enumerate() {
        let pos = y + 17. * i as f64 - if lines.len() == 2 && h == 40. { 5. } else { 0. };
        let fit = if line.len() > 18 {
            r#"textLength="128" lengthAdjust="spacingAndGlyphs""#
        } else {
            ""
        };
        write!(text, r#"<text y="{pos}" {fit}>{line}</text>"#).unwrap();
    }
    format!(
        r#"<g class="node {key} {}" transform="translate({} {})" data-node="{}"><title>{title}</title>{shape}{text}{handles}</g>"#,
        if selected { "selected" } else { "" },
        p.x,
        p.y,
        esc(id)
    )
}

fn path(a: Point, b: Point, ka: &str, kb: &str) -> (String, Point) {
    let (wa, ha) = radius(ka);
    let (wb, hb) = radius(kb);
    let (x, y, u, v) = (a.x, a.y, b.x, b.y);
    let dx = u - x;
    let dy = v - y;
    let s = dy.signum();
    let r = 10f64.min(dy.abs() / 2.);
    let left = x + wa;
    let right = u - wb - 3.;
    let mid = (left + right) / 2.;
    if dx <= 0. {
        let top = y.min(v) - 92.;
        return (
            format!("M{x} {} V{top} H{u} V{}", y - ha, v - hb - 3.),
            Point {
                x: (x + u) / 2.,
                y: top - 13.,
            },
        );
    }
    if dy.abs() < 1. {
        return (
            format!("M{left} {y} H{right}"),
            Point { x: mid, y: y - 15. },
        );
    }
    if (ka == "gateway" || dx < wa + wb + 20.) && dy.abs() > ha + 12. && right > x + 12. {
        return (
            format!(
                "M{x} {} V{} Q{x} {v} {} {v} H{right}",
                y + s * ha,
                v - s * r,
                x + r
            ),
            Point {
                x: (x + right) / 2.,
                y: v - 15.,
            },
        );
    }
    if kb == "end" && dy > hb + 12. {
        return (
            format!(
                "M{left} {y} H{} Q{u} {y} {u} {} V{}",
                u - r,
                y + s * r,
                v - s * (hb + 3.)
            ),
            Point {
                x: (left + u) / 2.,
                y: y - 15.,
            },
        );
    }
    (
        format!(
            "M{left} {y} H{} Q{mid} {y} {mid} {} V{} Q{mid} {v} {} {v} H{right}",
            mid - r,
            y + s * r,
            v - s * r,
            mid + r
        ),
        Point {
            x: mid,
            y: (y + v) / 2.,
        },
    )
}

impl App {
    pub fn draw(&mut self) {
        let Some(canvas) = get("canvas") else {
            return;
        };
        let mut layout = self.idx.layout();
        if layout.positions.is_empty() {
            set(
                "graph",
                "<div class='loading'>No connected process to display. Edit the source below.</div>",
            );
            return;
        }
        let width = canvas.client_width() as f64;
        let height = canvas.client_height() as f64;
        let fit = ((width - 84.) / layout.width)
            .min((height - 112.) / layout.height)
            .clamp(0.15, 1.15);
        self.scale = fit * self.zoom;
        let x = width / 2. - layout.width * self.scale / 2. + self.pan.x;
        let y = height / 2. + self.pan.y;
        let mut svg = format!(
            r##"<svg width="100%" height="100%"><defs><marker id="arrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto"><path fill="#9aa1b2" d="M0 0 8 4 0 8Z"/></marker></defs><g transform="translate({x} {y}) scale({})">"##,
            self.scale
        );
        let key = |id: &str| {
            self.idx
                .node(id)
                .map(|b| kind_icon(&b.kind))
                .unwrap_or("code")
        };
        for (id, p) in &mut layout.positions {
            if let Some(q) = self.positions.get(id) {
                *p = *q;
            }
        }
        for (i, e) in self.idx.edges.iter().enumerate() {
            let (d, pos) = path(
                layout.positions[&e.from],
                layout.positions[&e.to],
                key(&e.from),
                key(&e.to),
            );
            let title = match e.suffix.as_str() {
                "else" => "No",
                s if s.starts_with("when ") => "Yes",
                s => s.strip_prefix("as ").unwrap_or(s),
            };
            write!(svg,r#"<g data-a="edge:{i}" class="edge {}"><title>{} → {} {}</title><path d="{d}" marker-end="url(#arrow)"/><path d="{d}" class="hit"/><text x="{}" y="{}">{}</text></g>"#,if self.edge==Some(i){"selected"}else{""},esc(&e.from),esc(&e.to),esc(&e.suffix),pos.x,pos.y,esc(title)).unwrap();
        }
        for (id, p) in &layout.positions {
            svg.push_str(&draw_node(id, key(id), *p, self.state.selected == *id));
        }
        svg.push_str("</g></svg>");
        set("graph", &svg);
        set("percent", &format!("{}%", (self.zoom * 100.).round()));
        canvas.set_class_name(if self.hand {
            "hand"
        } else if self.connecting {
            "connecting"
        } else {
            ""
        });
    }
    pub fn start_drag(&mut self, e: &MouseEvent, target: &Element) {
        let pos = Point {
            x: e.client_x() as f64,
            y: e.client_y() as f64,
        };
        let node = target
            .closest("[data-node]")
            .unwrap()
            .and_then(|n| n.get_attribute("data-node"));
        let (id, initial) = if target.id() == "resize" {
            (
                "@resize".into(),
                Point {
                    x: 0.,
                    y: el("source").client_height() as f64,
                },
            )
        } else if self.hand || node.is_none() {
            ("@pan".into(), self.pan)
        } else {
            let id = node.unwrap();
            let p = self
                .positions
                .get(&id)
                .copied()
                .unwrap_or_else(|| self.idx.layout().positions[&id]);
            (id, p)
        };
        self.drag = Some(Drag {
            id,
            start: pos,
            initial,
        });
        e.prevent_default();
    }
    pub fn moving(&mut self, e: &MouseEvent) {
        let Some(d) = &self.drag else {
            return;
        };
        let dx = e.client_x() as f64 - d.start.x;
        let dy = e.client_y() as f64 - d.start.y;
        match d.id.as_str() {
            "@resize" => {
                self.panel_height = (d.initial.y - dy)
                    .min((el("center").client_height() - 222) as f64)
                    .max(110.) as i32;
                let _ =
                    el("source").set_attribute("style", &format!("height:{}px", self.panel_height));
            }
            "@pan" => {
                self.pan = Point {
                    x: d.initial.x + dx,
                    y: d.initial.y + dy,
                }
            }
            id => {
                self.positions.insert(
                    id.into(),
                    Point {
                        x: d.initial.x + dx / self.scale,
                        y: d.initial.y + dy / self.scale,
                    },
                );
            }
        }
        self.draw();
    }
}
