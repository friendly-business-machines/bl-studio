use crate::revision::Revision;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{Cursor, Write},
    ops::Range,
};

pub fn valid_path(path: &str) -> bool {
    !path.contains(['\\', ':'])
        && path
            .split('/')
            .all(|s| !s.is_empty() && !s.starts_with('.') && s != "target")
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct File {
    pub path: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub files: Vec<File>,
}

impl Project {
    pub fn example() -> Self {
        let files = [
            (
                "processes/order_approval.bl",
                include_str!("../examples/processes/order_approval.bl"),
            ),
            (
                "processes/approval.bl",
                include_str!("../examples/processes/approval.bl"),
            ),
            (
                "decisions/pricing.bl",
                include_str!("../examples/decisions/pricing.bl"),
            ),
            (
                "decisions/approve.bl",
                include_str!("../examples/decisions/approve.bl"),
            ),
            ("blkit.toml", include_str!("../examples/blkit.toml")),
        ]
        .into_iter()
        .map(|(path, text)| File {
            path: path.into(),
            text: text.into(),
        })
        .collect();
        Self {
            name: "order-service".into(),
            files,
        }
    }

    pub fn archive(&self) -> zip::result::ZipResult<Vec<u8>> {
        let mut writer = zip::ZipWriter::new(Cursor::new(vec![]));
        for file in &self.files {
            writer.start_file(&file.path, zip::write::SimpleFileOptions::default())?;
            writer.write_all(file.text.as_bytes())?;
        }
        Ok(writer.finish()?.into_inner())
    }

    pub fn revision(&self) -> Result<Revision, String> {
        self.files
            .iter()
            .find(|f| f.path == "blkit.toml")
            .map_or(Ok(Revision::Current), |f| Revision::resolve(&f.text))
    }
    pub fn problems(&self) -> Vec<(usize, String)> {
        // BLKit types are specific to their revision. Keep grouping and validation identical.
        macro_rules! check {
            ($project:expr,$kit:ident) => {{
                use $kit::{Program, parse, validate};
                let mut groups = BTreeMap::<_, (usize, Program)>::new();
                let mut errors = vec![];
                for (i, f) in $project
                    .files
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.path.ends_with(".bl"))
                {
                    match parse(&f.text) {
                        Ok(mut p) => {
                            let key = (p.namespace.clone(), p.version.clone());
                            if let Some((_, g)) = groups.get_mut(&key) {
                                g.records.append(&mut p.records);
                                g.enums.append(&mut p.enums);
                                g.processes.append(&mut p.processes);
                                g.tasks.append(&mut p.tasks);
                                g.decisions.append(&mut p.decisions);
                                g.peer_nodes.append(&mut p.peer_nodes);
                            } else {
                                groups.insert(key, (i, p));
                            }
                        }
                        Err(e) => errors.push((i, e.replace("<input>: ", ""))),
                    }
                }
                for (_, (i, p)) in groups {
                    if let Err(e) = validate(&p) {
                        errors.push((i, format!("{}: {e}", p.namespace)));
                    }
                }
                errors
            }};
        }
        match self.revision() {
            Ok(Revision::Current) => check!(self, blkit_current),
            Ok(Revision::Previous) => check!(self, blkit_transpiler),
            Err(e) => vec![(
                self.files
                    .iter()
                    .position(|f| f.path == "blkit.toml")
                    .unwrap_or(0),
                e,
            )],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Block {
    pub kind: String,
    pub name: String,
    pub file: usize,
    pub id: Range<usize>,
    pub body: Range<usize>,
    pub span: Range<usize>,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub suffix: String,
    pub span: Range<usize>,
    pub target: Range<usize>,
}
#[derive(Default, Debug)]
pub struct Index {
    pub nodes: Vec<Block>,
    pub processes: Vec<Block>,
    pub edges: Vec<Edge>,
}

// The compiler owns syntax and type checking. This small, tolerant source
// index supplies edit ranges, including while the file is half typed.
pub fn tokens(text: &str) -> Vec<Range<usize>> {
    let mut chars = text.char_indices().peekable();
    let mut result = vec![];
    while let Some((i, c)) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        match c {
            '#' => {
                while chars.next_if(|(_, c)| *c != '\n').is_some() {}
                continue;
            }
            '"' => {
                while let Some((_, c)) = chars.next() {
                    if c == '"' {
                        break;
                    }
                    if c == '\\' {
                        chars.next();
                    }
                }
            }
            '-' => {
                chars.next_if(|(_, c)| *c == '>');
            }
            c if c.is_alphanumeric() || c == '_' => {
                while chars
                    .next_if(|(_, c)| c.is_alphanumeric() || *c == '_')
                    .is_some()
                {}
            }
            _ => {}
        }
        result.push(i..chars.peek().map_or(text.len(), |(n, _)| *n));
    }
    result
}
fn group(text: &str) -> Option<(String, String)> {
    let t = tokens(text);
    let value = |key: &str| {
        let i = t.iter().position(|r| &text[r.clone()] == key)?;
        let rest = &t[i + 1..];
        let end = rest.iter().position(|r| &text[r.clone()] == ";")?;
        Some(
            rest[..end]
                .iter()
                .map(|r| &text[r.clone()])
                .collect::<String>(),
        )
    };
    Some((value("namespace")?, value("version")?))
}

pub fn blocks(file: usize, text: &str) -> Vec<Block> {
    let t = tokens(text);
    let mut result = vec![];
    let mut depth = 0usize;
    let mut start = 0;
    for (i, r) in t.iter().enumerate() {
        match &text[r.clone()] {
            "{" => {
                if depth == 0 {
                    start = i;
                }
                depth += 1;
            }
            "}" if depth > 0 => {
                depth -= 1;
                if depth != 0 || start < 2 {
                    continue;
                }
                let kind = &text[t[start - 2].clone()];
                if matches!(
                    kind,
                    "process"
                        | "start_event"
                        | "end_event"
                        | "decision_task"
                        | "input_request"
                        | "subprocess"
                        | "pause_for"
                        | "pause_until"
                        | "error_event"
                        | "cancel_event"
                        | "terminate_event"
                        | "xor_split"
                        | "or_split"
                        | "and_split"
                        | "xor_join"
                        | "or_join"
                        | "and_join"
                ) {
                    let id = t[start - 1].clone();
                    result.push(Block {
                        file,
                        kind: kind.into(),
                        name: text[id.clone()].into(),
                        id,
                        body: t[start].end..r.start,
                        span: t[start - 2].start..r.end,
                    });
                }
            }
            _ => {}
        }
    }
    result
}

impl Block {
    pub fn statements(&self, source: &str) -> Vec<Vec<Range<usize>>> {
        let mut result = vec![];
        let mut current = vec![];
        let mut depth = 0usize;
        for range in tokens(&source[self.body.clone()]) {
            let r = range.start + self.body.start..range.end + self.body.start;
            match &source[r.clone()] {
                "{" => {
                    depth += 1;
                    current.clear();
                }
                "}" => depth = depth.saturating_sub(1),
                ";" if depth == 0 => {
                    current.push(r);
                    result.push(std::mem::take(&mut current));
                }
                _ if depth == 0 => current.push(r),
                _ => {}
            }
        }
        result
    }
    pub fn edges(&self, text: &str) -> Vec<Edge> {
        self.statements(text)
            .into_iter()
            .filter_map(|s| {
                if s.len() < 5 || &text[s[0].clone()] != "flow" || &text[s[2].clone()] != "->" {
                    return None;
                }
                let end = s.last()?;
                Some(Edge {
                    from: text[s[1].clone()].into(),
                    to: text[s[3].clone()].into(),
                    suffix: text[s[3].end..end.start].trim().into(),
                    span: s[0].start..end.end,
                    target: s[3].clone(),
                })
            })
            .collect()
    }
}

impl Project {
    pub fn related(&self, active: usize) -> Vec<usize> {
        let key = group(&self.files[active].text);
        (0..self.files.len())
            .filter(|&i| {
                i == active
                    || (key.is_some()
                        && self.files[i].path.ends_with(".bl")
                        && group(&self.files[i].text) == key)
            })
            .collect()
    }
    pub fn index(&self, active: usize, process: usize) -> Index {
        let mut idx = Index::default();
        for i in self.related(active) {
            for b in blocks(i, &self.files[i].text) {
                if b.kind == "process" {
                    if i == active {
                        idx.processes.push(b);
                    }
                } else {
                    idx.nodes.push(b);
                }
            }
        }
        if let Some(p) = idx.processes.get(process) {
            idx.edges = p.edges(&self.files[active].text);
        }
        idx
    }

    pub fn rename(&mut self, b: &Block, new: &str) -> Result<(), String> {
        if !identifier(new) {
            return Err("Use a BL identifier with letters, digits and underscores.".into());
        }
        if b.name == new {
            return Ok(());
        }
        let mut edits = vec![];
        for file in self.related(b.file) {
            let text = &self.files[file].text;
            for block in blocks(file, text) {
                if block.name == new {
                    return Err(format!("{new} already exists."));
                }
                if file == b.file && block.id == b.id {
                    edits.push((file, block.id.clone()));
                }
                for s in block.statements(text) {
                    let keyword = &text[s[0].clone()];
                    if block.kind == "process"
                        && matches!(
                            keyword,
                            "flow" | "bind" | "repeat_pre" | "repeat_post" | "multi_instance"
                        )
                    {
                        for j in 1..s.len() - 1 {
                            if text[s[j].clone()] == b.name
                                && (j == 1
                                    || &text[s[j - 1].clone()] == "->"
                                    || (&text[s[j + 1].clone()] == "."
                                        && &text[s[j - 1].clone()] != "."))
                            {
                                edits.push((file, s[j].clone()));
                            }
                        }
                    } else if keyword == "split" && s.len() > 2 && text[s[1].clone()] == b.name {
                        edits.push((file, s[1].clone()));
                    }
                }
            }
        }
        edits.sort_by_key(|(file, r)| (*file, r.start));
        for (file, r) in edits.into_iter().rev() {
            self.files[file].text.replace_range(r, new);
        }
        Ok(())
    }
}

pub fn identifier(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with(|c: char| c.is_ascii_digit())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn token_class(s: &str) -> &'static str {
    match s {
        "namespace" | "version" | "start_event" | "end_event" | "process" | "decision_task"
        | "input_request" | "decision_table" | "literal_expression" | "xor_split" | "flow"
        | "bind" | "when" | "else" | "and" | "or" | "not" | "enum" | "rule" | "default"
        | "prompt" | "policy" | "context" | "pause_for" | "subprocess" => "kw",
        "input" | "output" | "expression" | "result" | "entry" => "port",
        "Number" | "Date" | "Bool" | "String" | "List" | "Table" | "Time" | "DateTime" => "type",
        _ if s.starts_with('"') => "str",
        _ if s.starts_with(|c: char| c.is_ascii_digit()) || matches!(s, "true" | "false") => "num",
        _ if s.starts_with(|c: char| c.is_ascii_alphabetic()) => "id",
        _ => "op",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_is_valid() {
        let p = Project::example();
        assert_eq!(p.problems(), vec![]);
        let idx = p.index(0, 0);
        assert_eq!(idx.nodes.len(), 6);
        assert_eq!(idx.edges.len(), 6);
    }
    #[test]
    fn preserving_rename() {
        let mut p = Project::example();
        p.files[0].text.push_str("\n# check_order {}\n");
        let b = p.index(0, 0).nodes[1].clone();
        p.rename(&b, "verify").unwrap();
        assert!(p.files[0].text.contains("when verify.needs_review"));
        assert!(p.files[0].text.ends_with("# check_order {}\n"));
        assert_eq!(p.problems(), vec![]);
    }

    #[test]
    fn broken_source_is_recoverable() {
        let mut p = Project::example();
        let valid = p.files[0].text.clone();
        p.files[0].text = valid.replace("1000", r#""wrong type""#);
        assert_eq!(p.problems()[0].0, 0);
        p.files[0].text = valid.trim_end_matches(['}', '\n']).to_owned();
        assert!(!p.problems().is_empty());
        assert!(p.index(0, 0).processes.is_empty());
        p.files[0].text = valid;
        assert!(p.problems().is_empty());
    }

    #[test]
    fn rename_checks_collisions_and_preserves_strings() {
        let mut p = Project::example();
        p.files[0].text = p.files[0]
            .text
            .replace("Approve this order?", "☑ check_order { # }");
        let node = p.index(0, 0).node("check_order").unwrap().clone();
        let original = p.files[0].text.clone();
        for invalid in ["manual_review", "not valid", "1", ""] {
            assert!(p.rename(&node, invalid).is_err());
            assert_eq!(p.files[0].text, original);
        }
        p.rename(&node, "route").unwrap();
        assert!(p.files[0].text.contains("☑ check_order { # }"));
        assert_eq!(p.index(0, 0).edges.len(), 6);
    }

    #[test]
    fn exported_files_match_sources() {
        use std::io::Read;
        let p = Project::example();
        let mut archive = zip::ZipArchive::new(Cursor::new(p.archive().unwrap())).unwrap();
        assert_eq!(archive.len(), p.files.len());
        for f in &p.files {
            let mut text = String::new();
            archive
                .by_name(&f.path)
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            assert_eq!(text, f.text);
        }
    }
}

#[cfg(test)]
mod revision_tests {
    use super::*;
    #[test]
    fn pins_dispatch_to_different_blkit_validators() {
        let mut project = Project::example();
        project.files[0].text = project.files[0].text.replacen(
            "start_event",
            "__BlPort = {id: Number};\nstart_event",
            1,
        );
        assert!(
            project
                .problems()
                .iter()
                .any(|(_, e)| e.contains("reserved generated name"))
        );
        let manifest = project.files.last_mut().unwrap();
        manifest.text = Revision::Previous.pin(&manifest.text);
        assert_eq!(project.problems(), vec![]);
        project
            .files
            .last_mut()
            .unwrap()
            .text
            .push_str("# bl-studio-revision: unknown");
        assert!(project.revision().is_err());
    }
}
