use crate::model::{blocks, token_class, tokens};
use gpui_kit::{
    Context, HighlightStyle, SharedString, Window,
    base::input::{
        EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter, Rope,
    },
    rgb,
};
use std::ops::Range;

#[derive(Default)]
pub struct BlSyntax {
    runs: Vec<(Range<usize>, HighlightStyle)>,
    folds: Vec<FoldRange>,
}
impl InputHighlighter for BlSyntax {
    fn language(&self) -> SharedString {
        "bl".into()
    }
    fn update(
        &mut self,
        _: Option<InputEdit>,
        text: &Rope,
        _: bool,
        _: &mut Window,
        _: &mut Context<EditorState>,
    ) {
        let src = text.to_string();
        self.runs.clear();
        let mut last = 0;
        let style = |color| HighlightStyle {
            color: Some(rgb(color).into()),
            ..Default::default()
        };
        for range in tokens(&src) {
            if last < range.start {
                self.runs.push((last..range.start, style(0x81879d)));
            }
            let color = match token_class(&src[range.clone()]) {
                "kw" => 0xc59bff,
                "port" => 0x89afff,
                "type" => 0x69d8b7,
                "str" => 0xe8a378,
                "num" => 0xefb773,
                "id" => 0xc5dffc,
                _ => 0xccc9df,
            };
            last = range.end;
            self.runs.push((range, style(color)));
        }
        if last < src.len() {
            self.runs.push((last..src.len(), style(0x81879d)));
        }
        self.folds = blocks(0, &src)
            .iter()
            .filter_map(|b| {
                let start = src[..b.span.start].matches('\n').count();
                let lines = src[b.span.clone()].matches('\n').count();
                (lines > 1).then(|| FoldRange::new(start, start + lines))
            })
            .collect();
    }
    fn styles(
        &self,
        r: &Range<usize>,
        _: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        let first = self.runs.partition_point(|(a, _)| a.end <= r.start);
        self.runs[first..]
            .iter()
            .take_while(|(a, _)| a.start < r.end)
            .map(|(a, s)| (a.start.max(r.start)..a.end.min(r.end), *s))
            .collect()
    }
    fn fold_ranges(&self, _: &Rope) -> Vec<FoldRange> {
        self.folds.clone()
    }
}
