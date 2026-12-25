use super::*;

#[derive(Clone)]
pub(super) struct TabDrag {
    pub source: usize,
    pub tab: Tab,
    pub title: String,
}
impl Render for TabDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(CONTROL))
            .text_color(rgb(FG))
            .text_size(px(13.))
            .border_b_2()
            .border_color(rgb(PURPLE))
            .px(px(12.))
            .py(px(7.))
            .child(self.title.clone())
    }
}

impl Group {
    pub(super) fn sync(
        &mut self,
        project: &Project,
        preserve_view: bool,
        w: &mut Window,
        cx: &mut Context<Studio>,
    ) {
        // Undo can remove a newly created file from several groups at once.
        let count = project.files.len();
        if self.active >= count {
            self.active = 0;
            self.process = 0;
            self.selected.clear();
            self.edge = None;
            self.positions.clear();
        }
        self.tabs
            .open
            .retain(|t| !matches!(t, Tab::File(i) if *i>=count));
        if !self.tabs.open.contains(&self.tabs.active) {
            self.tabs.activate(Tab::File(self.active));
        }
        self.idx = project.index(self.active, self.process);
        if self.process > 0 && self.process >= self.idx.processes.len() {
            self.process = 0;
            self.idx = project.index(self.active, 0);
        }
        if self.edge.is_some_and(|i| i >= self.idx.edges.len()) {
            self.edge = None;
        }
        let text = &project.files[self.active].text;
        if self.editor.read(cx).value().as_ref() != text {
            self.editor.update(cx, |s, cx| {
                let range = s.selected_range();
                let scroll = s.scroll_offset();
                s.set_value(text.clone(), w, cx);
                if preserve_view {
                    // Keep an inactive source view in place during edits in its sibling.
                    let start = text.floor_char_boundary(range.start);
                    let end = text.floor_char_boundary(range.end);
                    s.set_selected_range(start..end, cx);
                    s.set_scroll_offset(scroll, cx);
                }
            });
        }
    }
}

impl Studio {
    pub(super) fn snapshot(&self) -> Snapshot {
        Snapshot {
            group: self.group.id,
            project: self.project.clone(),
            active: self.group.active,
            process: self.group.process,
            selected: self.group.selected.clone(),
        }
    }
    pub(super) fn restore(&mut self, state: Snapshot, w: &mut Window, cx: &mut Context<Self>) {
        self.focus_group(state.group, w, cx);
        self.project = state.project;
        self.group.active = state.active;
        self.group.process = state.process;
        self.group.selected = state.selected;
        self.group.edge = None;
        self.group.tab_scroll.scroll_to_item(
            self.group
                .tabs
                .restore_file(state.active, self.project.files.len()),
        );
        self.focus.focus(w, cx);
        self.refresh(w, cx, true);
        if let Some(b) = self.node()
            && b.file == self.group.active
        {
            self.reveal(b.span.start, cx);
        }
    }

    pub(super) fn focus_group(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        if id == self.group.id || !self.others.contains_key(&id) {
            return;
        }
        for (field, is_id) in [(self.ident.clone(), true), (self.logic.clone(), false)] {
            if field.focus_handle(cx).is_focused(w) {
                self.commit_field(is_id, field.read(cx).value().to_string(), w, cx);
            }
        }
        if let Some(sim) = &mut self.group.sim {
            sim.pause();
        }
        let old = std::mem::replace(&mut self.group, self.others.remove(&id).unwrap());
        self.others.insert(old.id, old);
        self.typing = false;
        self.drag = None;
        self.focus.focus(w, cx);
        self.fields(w, cx);
        cx.notify();
    }

    pub(super) fn close_tab(&mut self, tab: Tab, w: &mut Window, cx: &mut Context<Self>) {
        if self.group.tabs.open.len() == 1 && self.group.tabs.active == tab {
            let old = self.group.id;
            if let Some(next) = self.layout.remove(old) {
                self.focus_group(next, w, cx);
                self.others.remove(&old);
            }
        } else if let Some(next) = self.group.tabs.close(tab) {
            self.activate(next, w, cx);
        }
    }

    pub(super) fn join_groups(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        for id in self.layout.order() {
            if let Some(g) = self.others.remove(&id) {
                for tab in g.tabs.open {
                    if !self.group.tabs.open.contains(&tab) {
                        self.group.tabs.open.push(tab);
                    }
                }
            }
        }
        self.layout = Layout::Leaf(self.group.id);
        self.activate(self.group.tabs.active, w, cx);
    }

    pub(super) fn split_active(&mut self, dir: Direction, w: &mut Window, cx: &mut Context<Self>) {
        self.split_tab(self.group.tabs.active, dir, w, cx);
    }

    fn split_tab(&mut self, tab: Tab, dir: Direction, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.next_group;
        self.next_group += 1;
        let mut new = Self::new_group(id, self.group.active, w, cx);
        new.process = self.group.process;
        new.selected = self.group.selected.clone();
        new.pane = self.group.pane;
        new.edge = self.group.edge;
        new.zoom = self.group.zoom;
        new.pan = self.group.pan;
        new.positions = self.group.positions.clone();
        new.sync(&self.project, false, w, cx);
        if tab == Tab::File(self.group.active) {
            let state = self.group.editor.read(cx);
            let range = state.selected_range();
            let scroll = state.scroll_offset();
            new.editor.update(cx, |s, cx| {
                s.set_selected_range(range, cx);
                s.set_scroll_offset(scroll, cx);
            });
        }
        // A chat has one composer. Move it, leaving its context file available.
        if let Tab::Chat(_) = tab {
            if self.group.tabs.active == tab {
                self.activate(Tab::File(self.group.active), w, cx);
            }
            self.group.tabs.close(tab);
            new.tabs = Tabs {
                open: vec![tab],
                active: tab,
            };
        } else if tab != Tab::File(new.active) {
            new.tabs.open.clear();
        }
        self.layout.split(self.group.id, id, dir);
        self.others.insert(id, new);
        self.focus_group(id, w, cx);
        self.activate(tab, w, cx);
    }

    pub(super) fn drop_tab(
        &mut self,
        drag: &TabDrag,
        target: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dir = self
            .drop_target
            .take()
            .filter(|(id, _)| *id == target)
            .and_then(|(_, zone)| zone);
        self.focus_group(drag.source, w, cx);
        if target != drag.source || (dir.is_some() && self.group.tabs.open.len() > 1) {
            self.close_tab(drag.tab, w, cx);
        }
        self.focus_group(target, w, cx);
        if let Some(dir) = dir {
            self.split_tab(drag.tab, dir, w, cx);
        } else {
            self.activate(drag.tab, w, cx);
        }
        cx.notify();
    }
}
