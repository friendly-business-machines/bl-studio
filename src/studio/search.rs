use super::*;

struct Hit {
    file: usize,
    line: usize,
    text: String,
    cmd: Cmd,
}

impl Studio {
    fn matches(&self, cx: &App) -> Vec<Hit> {
        let query = self.find.read(cx).value().to_ascii_lowercase();
        let mut hits = Vec::new();
        if query.is_empty() {
            return hits;
        }
        for (i, file) in self.project.files.iter().enumerate() {
            if file.path.to_ascii_lowercase().contains(&query) {
                hits.push(Hit {
                    file: i,
                    line: 0,
                    text: file.path.clone(),
                    cmd: Cmd::File(i),
                });
            }
            let mut start = 0;
            for (line, s) in file.text.split_inclusive('\n').enumerate() {
                if let Some(at) = s.to_ascii_lowercase().find(&query) {
                    let offset = start + at;
                    hits.push(Hit {
                        file: i,
                        line: line + 1,
                        text: s.trim().to_string(),
                        cmd: Cmd::Hit(i, offset..offset + query.len()),
                    });
                }
                start += s.len();
                if hits.len() >= 300 {
                    return hits;
                }
            }
        }
        hits
    }
    pub(super) fn first_match(&self, cx: &App) -> Option<Cmd> {
        self.matches(cx).into_iter().next().map(|h| h.cmd)
    }
    pub(super) fn search_panel(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let hits = self.matches(cx);
        let hint = match hits.len() {
            0 if self.find.read(cx).value().is_empty() => {
                "Search names and source across this project.".into()
            }
            0 => "No results".into(),
            1 => "1 result".into(),
            300.. => "First 300 results".into(),
            n => format!("{n} results"),
        };
        let mut results = col()
            .id("search-results")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll();
        let mut last = None;
        for (n, h) in hits.into_iter().enumerate() {
            if last != Some(h.file) {
                results = results.child(
                    tap(cx, format!("result-file-{}", h.file), Cmd::File(h.file))
                        .h(px(32.))
                        .flex_shrink_0()
                        .px(px(12.))
                        .gap(px(6.))
                        .bg(rgb(CONTROL))
                        .child(ic(I::FileText, 14.).text_color(rgb(PURPLE)))
                        .child(
                            div()
                                .truncate()
                                .child(self.project.files[h.file].path.clone()),
                        ),
                );
                last = Some(h.file);
            }
            if h.line > 0 {
                results = results.child(
                    tap(cx, format!("result-{n}"), h.cmd)
                        .h(px(28.))
                        .flex_shrink_0()
                        .px(px(12.))
                        .gap(px(7.))
                        .text_size(px(12.))
                        .child(
                            div()
                                .text_color(rgb(MUTED))
                                .w(px(24.))
                                .flex_shrink_0()
                                .child(h.line.to_string()),
                        )
                        .child(div().truncate().child(h.text)),
                );
            }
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
                    .child(heading("SEARCH"))
                    .child(space())
                    .child(tool(cx, "clear-search", I::X, Cmd::Find(true))),
            )
            .child(
                col()
                    .p(px(12.))
                    .gap(px(10.))
                    .child(Input::new(&self.find))
                    .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child(hint)),
            )
            .child(results)
    }
}
