use super::*;
use std::fmt::Write;
fn file_icon(path: &str) -> String {
    if path.ends_with(".toml") {
        icon("toml")
    } else {
        r#"<span class="bl">BL</span>"#.into()
    }
}
fn section(title: &str, body: &str) -> String {
    format!(
        r#"<details open><summary>{}{title}</summary>{body}</details>"#,
        icon("down")
    )
}
fn field(title: &str, action: &str, value: &str) -> String {
    format!(
        r#"<label>{title}<input autocomplete="off" spellcheck="false" data-field="{action}" value="{}"></label>"#,
        esc(value)
    )
}
fn highlights(text: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for r in tokens(text) {
        let gap = &text[last..r.start];
        if gap.contains('#') {
            write!(out, "<i>{}</i>", esc(gap)).unwrap()
        } else {
            out.push_str(gap);
        }
        let s = &text[r.clone()];
        let class = token_class(s);
        write!(out, "<span class='{class}'>{}</span>", esc(s)).unwrap();
        last = r.end;
    }
    writeln!(out, "<i>{}</i>", esc(&text[last..])).unwrap();
    out
}

impl App {
    fn tree(&self) -> String {
        let mut tree = String::new();
        let mut seen = HashSet::new();
        for (i, f) in self.state.project.files.iter().enumerate() {
            let mut depth = 0;
            let mut folder = String::new();
            let mut hidden = false;
            for name in f.path.split('/').take(f.path.matches('/').count()) {
                folder.push_str(name);
                folder.push('/');
                hidden = self.collapsed.contains(&folder);
                if seen.insert(folder.clone()) {
                    write!(tree,r#"<button class="row" style="padding-left:{}px" data-a="folder:{}">{}{}{}</button>"#,13+depth*15,esc(&folder),icon(if hidden{"next"}else{"down"}),icon(if hidden{"folder"}else{"open"}),esc(name)).unwrap();
                }
                if hidden {
                    break;
                }
                depth += 1;
            }
            if !hidden {
                write!(tree,r#"<button class="row {}" style="padding-left:{}px" data-a="file:{i}">{}<span>{}</span></button>"#,if self.state.active==i{"current"}else{""},34+depth*15,file_icon(&f.path),esc(basename(&f.path))).unwrap();
            }
        }
        tree
    }
    pub fn outline(&self) -> String {
        let mut s = String::new();
        for (i, p) in self.idx.processes.iter().enumerate() {
            write!(
                s,
                r#"<button class="row" data-a="process:{i}">{}<span>{}</span></button>"#,
                icon("diagram"),
                esc(&p.name)
            )
            .unwrap();
        }
        for b in &self.idx.nodes {
            if !self.idx.edges.is_empty()
                && !self
                    .idx
                    .edges
                    .iter()
                    .any(|e| e.from == b.name || e.to == b.name)
            {
                continue;
            }
            write!(
                s,
                r#"<button class="row sub {}" data-a="node:{}">{}<span>{}</span></button>"#,
                if self.state.selected == b.name {
                    "current"
                } else {
                    ""
                },
                esc(&b.name),
                icon(kind_icon(&b.kind)),
                esc(&b.name)
            )
            .unwrap();
        }
        s
    }
    fn sidebar(&self) -> String {
        format!(
            r#"<aside id="sidebar"><div class="heading">Explorer<div class="spacer"></div>{}{}</div>
        <details open class="project"><summary>{}<b>{}</b></summary><div id="tree">{}</div></details>
        <details open class="outline"><summary>{}Outline</summary><div id="outline">{}</div></details></aside>"#,
            btn("new", "new", "New BL file"),
            btn("open", "open", "Open files"),
            icon("down"),
            esc(&self.state.project.name),
            self.tree(),
            icon("down"),
            self.outline()
        )
    }
    pub fn properties(&self) -> String {
        let mut s = String::new();
        if let Some(e) = self.route() {
            write!(
                s,
                "<div class='identity'>{}<div>Sequence flow<small>{} → {}</small></div></div>",
                icon("link"),
                esc(&e.from),
                esc(&e.to)
            )
            .unwrap();
            s += &section("Routing", &field("Condition or label", "suffix", &e.suffix));
            s += "<p>Use <code>when expression</code>, <code>else</code>, or leave blank for an unconditional flow.</p><button data-a='add' class='wide'>Insert node</button><button class='wide' data-a='remove-edge'>Delete flow</button>";
        } else if let Some(b) = self.node() {
            let source = &self.state.project.files[b.file].text;
            let statements = b.statements(source);
            write!(
                s,
                "<div class='identity'>{}<div>{}<small>{}</small></div></div>",
                icon(kind_icon(&b.kind)),
                label(&b.name),
                label(&b.kind)
            )
            .unwrap();
            let mut fields = field("ID", "rename", &b.name);
            for r in &statements {
                if r.len() >= 3 && matches!(&source[r[0].clone()], "prompt" | "duration" | "split")
                {
                    fields += &field(
                        &label(&source[r[0].clone()]),
                        &format!("edit:{}:{}", r[1].start, r.last().unwrap().start),
                        &source[r[1].start..r.last().unwrap().start],
                    );
                }
            }
            s += &section("General", &fields);
            for (key, title) in [("input", "Inputs"), ("output", "Outputs")] {
                let mut ports = String::new();
                for r in &statements {
                    if r.len() < 5 || &source[r[0].clone()] != key {
                        continue;
                    }
                    let ty = &source[r[3].start
                        ..r.iter()
                            .find(|i| &source[(*i).clone()] == "=")
                            .unwrap_or(r.last().unwrap())
                            .start];
                    write!(ports,r#"<button class="port-row" data-a="goto:{}:{}">{}<span>{}</span><code>{}</code></button>"#,b.file,r[0].start,icon(if key=="input"{"in"}else{"out"}),esc(&source[r[1].clone()]),esc(ty.trim())).unwrap();
                }
                if !ports.is_empty() {
                    s += &section(title, &ports);
                }
            }
            let body = &source[b.body.clone()];
            let t = tokens(body);
            if let Some(i) = t.iter().position(|r| &body[r.clone()] == "expression")
                && let Some(end) = t[i + 1..].iter().find(|r| &body[(*r).clone()] == ";")
                && t[i + 1].start < end.start
            {
                let start = b.body.start + t[i + 1].start;
                let stop = b.body.start + end.start;
                let expression = &source[start..stop];
                s += &section(
                    "Logic",
                    &format!(
                        r#"<label>Literal expression<textarea spellcheck="false" data-field="edit:{start}:{stop}">{}</textarea></label>"#,
                        esc(expression)
                    ),
                );
            }
            write!(
                s,
                r#"<button class="wide" data-a="goto:{}:{}">{} View in source</button>"#,
                b.file,
                b.span.start,
                icon("code")
            )
            .unwrap();
        } else {
            write!(
                s,
                "<div class='identity'>{}<div>{}<small>{}</small></div></div>",
                icon("diagram"),
                self.process()
                    .map(|p| label(&p.name))
                    .unwrap_or_else(|| esc(basename(&self.file().path))),
                if self.process().is_some() {
                    "Process"
                } else {
                    "Source file"
                }
            )
            .unwrap();
            s += &section(
                "General",
                &format!(
                    "<p>{} declarations<br>{} flows</p>",
                    self.idx.nodes.len(),
                    self.idx.edges.len()
                ),
            );
            s += "<p>Select a node or flow to inspect its properties.</p>";
        }
        s
    }
    fn tabs(&self) -> String {
        let mut s = String::new();
        for i in &self.tabs {
            let f = &self.state.project.files[*i];
            write!(
                s,
                r#"<div class="tab {}"><button data-a="file:{i}" title="{}">{}{}</button>{}</div>"#,
                if self.state.active == *i {
                    "active"
                } else {
                    ""
                },
                esc(&f.path),
                file_icon(&f.path),
                esc(basename(&f.path)),
                btn(&format!("close:{i}"), "close", "Close tab")
            )
            .unwrap();
        }
        s
    }
    fn crumb(&self) -> String {
        let mut s = String::new();
        for path in self.file().path.split('/') {
            if !s.is_empty() {
                s += &icon("next");
            }
            if path.ends_with(".bl") || path.ends_with(".toml") {
                s += &file_icon(path);
            }
            s += &esc(path);
        }
        if let Some(p) = self.process() {
            s += &icon("next");
            write!(
                s,
                "<button data-a='processes'>{}{} {}</button>",
                icon("diagram"),
                esc(&p.name),
                if self.idx.processes.len() > 1 {
                    icon("down")
                } else {
                    String::new()
                }
            )
            .unwrap();
        }
        s
    }
    fn canvas(&self) -> String {
        format!(
            r#"<div id="canvas"><div id="graph"></div>
          <div class="tools float"><button data-a="pointer" class="{}" title="Select">{}</button><button data-a="hand" class="{}" title="Pan">{}</button><em></em>
          {}<button data-a="connect" class="{}" title="Connect nodes">{}</button>{}<em></em>{}{}</div>
          <div class="zoom float">{}<button id="percent" data-a="zoom-reset">100%</button>{}<em></em>{}</div>
          <div class="float layout">{}</div></div>"#,
            if !self.hand && !self.connecting {
                "on"
            } else {
                ""
            },
            icon("pointer"),
            if self.hand { "on" } else { "" },
            icon("hand"),
            btn("add", "plus", "Insert a node"),
            if self.connecting { "on" } else { "" },
            icon("link"),
            btn("layout", "layout", "Auto layout"),
            btn("undo", "undo", "Undo (Ctrl Z)"),
            btn("redo", "redo", "Redo (Ctrl Shift Z)"),
            btn("minus", "minus", "Zoom out"),
            btn("plus", "plus", "Zoom in"),
            btn("fit", "fit", "Fit diagram"),
            btn("diagram", "expand", "Toggle full diagram")
        )
    }
    fn source_panel(&self) -> String {
        let body: String = if self.problems {
            if self.errors.is_empty() {
                "<p>No problems found by BLKit.</p>".into()
            } else {
                self.errors.iter().map(|(i,e)|format!("<button class='problem' data-a='file:{i}'>{}<span>{} — {}</span></button>",icon("error"),esc(&self.state.project.files[*i].path),esc(e))).collect()
            }
        } else {
            r#"<div class="editing"><div id="numbers"></div><div class="codearea"><div id="active-line"></div><pre id="highlight"></pre><textarea id="editor" wrap="off" spellcheck="false" autocomplete="off" autocorrect="off" autocapitalize="off" aria-label="BL source"></textarea></div></div>"#.into()
        };
        let style = if self.mode == Mode::Source {
            "flex:1;height:auto".into()
        } else if self.panel_height > 0 {
            format!("height:{}px", self.panel_height)
        } else {
            String::new()
        };
        format!(
            r#"<section id="source" style="{style}"><div id="resize"></div><div class="bar">
        <button class="{}" data-a="source">{} Source</button><button class="{}" data-a="problems">Problems <span id="count">{}</span></button>
        <div class="spacer"></div>{}{}</div><div class="body">{body}</div></section>"#,
            if !self.problems { "active" } else { "" },
            icon("code"),
            if self.problems { "active" } else { "" },
            self.errors.len(),
            btn(
                "maximize",
                if self.mode == Mode::Source {
                    "collapse"
                } else {
                    "expand"
                },
                "Toggle full source"
            ),
            btn("hide", "close", "Hide bottom panel")
        )
    }
    pub fn status(&self) {
        set("count", &self.errors.len().to_string());
        set(
            "health",
            &if self.errors.is_empty() {
                format!("{} No problems", icon("valid"))
            } else {
                format!(
                    "{} {} problem{}",
                    icon("error"),
                    self.errors.len(),
                    if self.errors.len() == 1 { "" } else { "s" }
                )
            },
        );
        set("saved", if self.dirty { "Saved locally" } else { "" });
    }
    pub fn render(&mut self) {
        self.typing = false;
        let mode = if self.mode == Mode::Diagram {
            "diagram"
        } else if self.mode == Mode::Source {
            "source-only"
        } else {
            "split"
        };
        let html = format!(
            r#"<header><strong><img src="./mark.svg" alt="">BL Studio</strong><em></em>
        <button data-a="project" class="project-name">{}<span>{}</span>{}</button>
        <button class="search" data-a="search">{} Search files and symbols <kbd>Ctrl P</kbd></button>
        <div class="spacer"></div><button data-a="validate" class="validate">{} Validate</button><em></em>
        <div class="save"><button data-a="save" title="Download current file (Ctrl S)">{} Save</button>{}</div></header>
        <main class="{mode}"><nav>{}{}{}<div class="spacer"></div>{}{}</nav>{}
        <div id="center"><div class="tabbar"><div class="tabs">{}</div><div class="spacer"></div>{}{}{}</div>
        <div class="crumb" id="crumb">{}</div>{}{}</div>{}</main>
        <footer><button data-a="project">{} {}</button><em></em><button id="health" data-a="problems"></button><span id="saved"></span><div class="spacer"></div><span id="cursor"></span><span>Spaces: 2</span><span>UTF-8</span><span>{} {}</span><em></em><span>BLKit 0.1.0</span></footer>"#,
            icon("folder"),
            esc(&self.state.project.name),
            icon("down"),
            icon("search"),
            icon("play"),
            icon("save"),
            btn("download", "down", "Export options"),
            btn("left", "files", "Explorer"),
            btn("search", "search", "Search files and symbols"),
            btn("processes", "diagram", "Processes"),
            btn("help", "help", "Help and shortcuts"),
            btn("settings", "settings", "View settings"),
            if self.left {
                self.sidebar()
            } else {
                String::new()
            },
            self.tabs(),
            btn("left", "left", "Toggle explorer"),
            btn("panel", "bottom", "Toggle source"),
            btn("right", "right", "Toggle properties"),
            self.crumb(),
            if self.mode != Mode::Source {
                self.canvas()
            } else {
                String::new()
            },
            if self.mode != Mode::Diagram {
                self.source_panel()
            } else {
                String::new()
            },
            if self.right {
                format!(
                    "<aside id='props'><div class='heading'>Properties<div class='spacer'></div>{}</div><div id='inspect'>{}</div></aside>",
                    btn("right", "close", "Hide properties"),
                    self.properties()
                )
            } else {
                String::new()
            },
            icon("branch"),
            esc(&self.state.project.name),
            icon("braces"),
            if self.file().path.ends_with(".bl") {
                "BL"
            } else {
                "TOML"
            }
        );
        set("app", &html);
        self.refresh_views();
        if let Ok(Some(tab)) = el("center").query_selector(".tab.active") {
            tab.scroll_into_view();
        }
    }
    pub fn refresh_views(&mut self) {
        self.draw();
        self.status();
        if get("editor").is_some() {
            editor().set_value(&self.file().text);
            self.highlight();
            let offset = self
                .node()
                .filter(|b| b.file == self.state.active)
                .map(|b| b.span.start)
                .or_else(|| self.route().map(|e| e.span.start))
                .unwrap_or(0);
            self.scroll_to(offset, false);
        }
    }
    pub fn select_at_cursor(&mut self) {
        let pos = editor().selection_start().ok().flatten().unwrap_or(0) as usize;
        let mut units = 0;
        let offset = self
            .file()
            .text
            .char_indices()
            .find_map(|(i, c)| {
                if units >= pos {
                    return Some(i);
                }
                units += c.len_utf16();
                None
            })
            .unwrap_or(self.file().text.len());
        let name = self
            .idx
            .nodes
            .iter()
            .find(|b| b.file == self.state.active && b.span.contains(&offset))
            .map(|b| b.name.clone())
            .unwrap_or_default();
        let edge = self.idx.edges.iter().position(|e| e.span.contains(&offset));
        if name != self.state.selected || self.edge != edge {
            self.state.selected = name;
            self.edge = edge;
            self.draw();
            set("outline", &self.outline());
            set("inspect", &self.properties());
        }
    }
    pub fn scroll_to(&self, offset: usize, focus: bool) {
        let ed = editor();
        let prefix = &self.file().text[..offset];
        let pos = prefix.encode_utf16().count() as u32;
        let _ = ed.set_selection_range(pos, pos);
        if focus {
            let _ = ed.focus();
        }
        ed.set_scroll_top(((prefix.matches('\n').count() as i32 - 1) * 22 + 10).max(0));
        self.sync_scroll();
    }
    pub fn highlight(&self) {
        let text = &self.file().text;
        set("highlight", &highlights(text));
        set(
            "numbers",
            &(1..=text.matches('\n').count() + 1)
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    pub fn sync_scroll(&self) {
        if get("editor").is_none() {
            return;
        }
        let ed = editor();
        let top = ed.scroll_top();
        let pos = ed.selection_start().unwrap_or_default().unwrap_or(0);
        let (mut line, mut col) = (1, 1);
        for c in ed.value().encode_utf16().take(pos as usize) {
            if c == 10 {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        set("cursor", &format!("Ln {line}, Col {col}"));
        for (id, left, y) in [
            ("numbers", 0, top),
            ("highlight", ed.scroll_left(), top),
            ("active-line", 0, top - (line - 1) * 22),
        ] {
            let _ = el(id).set_attribute(
                "style",
                &format!("transform:translate({}px,{}px)", -left, -y),
            );
        }
    }
    pub fn update_source(&mut self) {
        if !self.typing {
            self.checkpoint();
            self.typing = true;
        }
        *self.text() = editor().value();
        self.refresh();
        self.persist();
        self.highlight();
        self.sync_scroll();
        self.draw();
        self.status();
        set("crumb", &self.crumb());
        set("outline", &self.outline());
        set("inspect", &self.properties());
    }
}
