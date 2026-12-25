//! The tab strip holds references to workspace files and session chats.
//! Closing a tab never deletes its underlying document or conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    File(usize),
    Chat(usize),
}

pub struct Tabs {
    pub open: Vec<Tab>,
    pub active: Tab,
}

impl Tabs {
    pub fn new(file: usize) -> Self {
        Self {
            open: vec![Tab::File(file)],
            active: Tab::File(file),
        }
    }

    pub fn chat(&self) -> Option<usize> {
        match self.active {
            Tab::Chat(i) => Some(i),
            Tab::File(_) => None,
        }
    }

    pub fn activate(&mut self, tab: Tab) -> usize {
        self.active = tab;
        if let Some(index) = self.open.iter().position(|t| *t == tab) {
            return index;
        }
        self.open.push(tab);
        self.open.len() - 1
    }

    /// Keep the current view if possible, then prefer the next tab to the right.
    pub fn close(&mut self, tab: Tab) -> Option<Tab> {
        if self.open.len() <= 1 {
            return None;
        }
        let index = self.open.iter().position(|t| *t == tab)?;
        self.open.remove(index);
        if self.active != tab {
            return None;
        }
        self.active = self.open[index.min(self.open.len() - 1)];
        Some(self.active)
    }

    pub fn restore_file(&mut self, file: usize, count: usize) -> usize {
        self.open
            .retain(|t| !matches!(t, Tab::File(i) if *i >= count));
        self.activate(Tab::File(file))
    }
}

#[cfg(test)]
mod tests {
    use super::{Tab::*, Tabs};

    #[test]
    fn chat_and_file_ids_are_distinct_and_activation_is_idempotent() {
        let mut tabs = Tabs::new(0);
        tabs.activate(Chat(0));
        tabs.activate(Chat(1));
        assert_eq!(tabs.activate(Chat(0)), 1);
        assert_eq!(tabs.open, [File(0), Chat(0), Chat(1)]);
        assert_eq!(tabs.close(Chat(0)), Some(Chat(1)));
        assert_eq!(tabs.close(File(0)), None);
        assert_eq!(tabs.chat(), Some(1));
        tabs.activate(Chat(0));
        assert_eq!(tabs.close(Chat(0)), Some(Chat(1)));
    }

    #[test]
    fn undo_file_creation_keeps_chat_tabs() {
        let mut tabs = Tabs::new(1);
        tabs.activate(Chat(3));
        tabs.restore_file(0, 1);
        assert_eq!(tabs.open, [Chat(3), File(0)]);
        assert_eq!(tabs.chat(), None);
        tabs.close(Chat(3));
        tabs.close(File(0));
        assert_eq!(tabs.open, [File(0)]);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub fn drop_zone(x: f32, y: f32) -> Option<Self> {
        if y < 0. || !(0. ..=1.).contains(&x) || y > 1. {
            return None;
        }
        if x < 0.22 {
            Some(Self::Left)
        } else if x > 0.78 {
            Some(Self::Right)
        } else if y < 0.22 {
            Some(Self::Up)
        } else if y > 0.78 {
            Some(Self::Down)
        } else {
            None
        }
    }
}

/// Each branch divides only its own rectangle. Group IDs stay stable on resize,
/// so moving a divider does not recreate either editor or its scroll state.
#[derive(Debug)]
pub enum Layout {
    Leaf(usize),
    Split {
        divider: usize,
        horizontal: bool,
        ratio: f32,
        first: Box<Layout>,
        second: Box<Layout>,
    },
}

impl Layout {
    pub fn split(&mut self, target: usize, new: usize, direction: Direction) -> bool {
        match self {
            Self::Split { first, second, .. } => {
                first.split(target, new, direction) || second.split(target, new, direction)
            }
            Self::Leaf(id) if *id == target => {
                let (a, b) = if matches!(direction, Direction::Left | Direction::Up) {
                    (new, target)
                } else {
                    (target, new)
                };
                *self = Self::Split {
                    divider: new,
                    horizontal: direction.horizontal(),
                    ratio: 0.5,
                    first: Box::new(Self::Leaf(a)),
                    second: Box::new(Self::Leaf(b)),
                };
                true
            }
            _ => false,
        }
    }

    pub fn resize(&mut self, target: usize, fraction: f32) -> bool {
        let Self::Split {
            divider,
            ratio,
            first,
            second,
            ..
        } = self
        else {
            return false;
        };
        if *divider == target {
            *ratio = fraction.clamp(0.1, 0.9);
            true
        } else {
            first.resize(target, fraction) || second.resize(target, fraction)
        }
    }

    pub fn order(&self) -> Vec<usize> {
        match self {
            Self::Leaf(id) => vec![*id],
            Self::Split { first, second, .. } => {
                let mut ids = first.order();
                ids.extend(second.order());
                ids
            }
        }
    }

    /// Promote the sibling subtree, returning a neighboring group for focus.
    pub fn remove(&mut self, target: usize) -> Option<usize> {
        let Self::Split { first, second, .. } = self else {
            return None;
        };
        let neighbor = if matches!(**first,Self::Leaf(id) if id==target) {
            second
        } else if matches!(**second,Self::Leaf(id) if id==target) {
            first
        } else {
            return first.remove(target).or_else(|| second.remove(target));
        };
        *self = std::mem::replace(&mut **neighbor, Self::Leaf(target));
        self.order().first().copied()
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn nested_splits_keep_neighboring_groups_and_independent_sizes() {
        let mut layout = Layout::Leaf(0);
        layout.split(0, 1, Direction::Right);
        layout.split(1, 2, Direction::Down);
        layout.split(0, 3, Direction::Left);
        assert_eq!(layout.order(), [3, 0, 1, 2]);
        assert!(layout.resize(2, 0.77));
        assert_eq!(layout.remove(0), Some(3));
        assert_eq!(layout.remove(3), Some(1));
        assert!(matches!(
            layout,
            Layout::Split {
                horizontal: false,
                ratio: 0.77,
                ..
            }
        ));
        assert_eq!(layout.remove(1), Some(2));
        assert_eq!(layout.remove(2), None);
        assert_eq!(layout.order(), [2]);
    }

    #[test]
    fn drop_edges_leave_room_for_moving_between_groups() {
        assert_eq!(Direction::drop_zone(0.5, 0.5), None);
        assert_eq!(Direction::drop_zone(0.95, 0.7), Some(Direction::Right));
        assert_eq!(Direction::drop_zone(0.45, 0.1), Some(Direction::Up));
        assert_eq!(Direction::drop_zone(0.4, 0.91), Some(Direction::Down));
        assert!(Direction::Left.horizontal());
    }
}
