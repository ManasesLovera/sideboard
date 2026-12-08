use crate::document::Document;
use crate::element::Element;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use uuid::Uuid;

const DEFAULT_LIMIT: usize = 250;
const MERGE_WINDOW: Duration = Duration::from_millis(900);

/// Optional identity for coalescing repeated edits, such as dragging a slider
/// or typing in a text field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MergeKey {
    pub id: Uuid,
    pub field: &'static str,
}

/// A reversible document edit. Commands are recorded after their effect has
/// already been applied to the document, so live drags can be committed as a
/// single history entry on pointer release.
#[derive(Clone, Debug)]
pub enum Command {
    Add {
        elements: Vec<Element>,
    },
    Remove {
        entries: Vec<(usize, Element)>,
    },
    Replace {
        before: Vec<Element>,
        after: Vec<Element>,
    },
    Order {
        before: Vec<Uuid>,
        after: Vec<Uuid>,
    },
}

impl Command {
    pub fn apply(&self, document: &mut Document) {
        match self {
            Command::Add { elements } => {
                for element in elements {
                    if !document.contains(element.id) {
                        document.elements.push(element.clone());
                    }
                }
                document.touch();
            }
            Command::Remove { entries } => {
                let ids: HashSet<Uuid> = entries.iter().map(|(_, element)| element.id).collect();
                document.remove_ids(&ids);
            }
            Command::Replace { after, .. } => {
                for element in after {
                    document.replace(element.clone());
                }
            }
            Command::Order { after, .. } => {
                document.reorder_to(after);
            }
        }
    }

    pub fn revert(&self, document: &mut Document) {
        match self {
            Command::Add { elements } => {
                let ids: HashSet<Uuid> = elements.iter().map(|element| element.id).collect();
                document.remove_ids(&ids);
            }
            Command::Remove { entries } => {
                for (index, element) in entries {
                    if !document.contains(element.id) {
                        let index = (*index).min(document.elements.len());
                        document.elements.insert(index, element.clone());
                    }
                }
                document.touch();
            }
            Command::Replace { before, .. } => {
                for element in before {
                    document.replace(element.clone());
                }
            }
            Command::Order { before, .. } => {
                document.reorder_to(before);
            }
        }
    }

    /// Fold `newer` into this command when both describe the same elements.
    fn merge_after(&mut self, newer: &Command) -> bool {
        match (self, newer) {
            (
                Command::Replace {
                    after: existing, ..
                },
                Command::Replace {
                    after: incoming, ..
                },
            ) => {
                let existing_ids: HashSet<Uuid> =
                    existing.iter().map(|element| element.id).collect();
                let incoming_ids: HashSet<Uuid> =
                    incoming.iter().map(|element| element.id).collect();
                if existing_ids != incoming_ids {
                    return false;
                }
                for target in existing.iter_mut() {
                    if let Some(replacement) =
                        incoming.iter().find(|element| element.id == target.id)
                    {
                        *target = replacement.clone();
                    }
                }
                true
            }
            _ => false,
        }
    }
}

struct Entry {
    command: Command,
    label: String,
    merge: Option<MergeKey>,
    recorded_at: Instant,
}

/// Bounded undo/redo stack.
pub struct History {
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    limit: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::new(DEFAULT_LIMIT)
    }
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Record an already-applied command.
    pub fn record(&mut self, command: Command, label: impl Into<String>, merge: Option<MergeKey>) {
        let label = label.into();
        if let Some(key) = merge {
            if let Some(last) = self.undo.last_mut() {
                if last.merge == Some(key)
                    && last.recorded_at.elapsed() <= MERGE_WINDOW
                    && last.command.merge_after(&command)
                {
                    last.recorded_at = Instant::now();
                    last.label = label;
                    self.redo.clear();
                    return;
                }
            }
        }

        self.redo.clear();
        self.undo.push(Entry {
            command,
            label,
            merge,
            recorded_at: Instant::now(),
        });
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
    }

    pub fn undo(&mut self, document: &mut Document) -> Option<String> {
        let entry = self.undo.pop()?;
        entry.command.revert(document);
        let label = entry.label.clone();
        self.redo.push(Entry {
            command: entry.command,
            label: entry.label,
            merge: None,
            recorded_at: Instant::now(),
        });
        Some(label)
    }

    pub fn redo(&mut self, document: &mut Document) -> Option<String> {
        let entry = self.redo.pop()?;
        entry.command.apply(document);
        let label = entry.label.clone();
        self.undo.push(Entry {
            command: entry.command,
            label: entry.label,
            merge: None,
            recorded_at: Instant::now(),
        });
        Some(label)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|entry| entry.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|entry| entry.label.as_str())
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    pub fn depth(&self) -> usize {
        self.undo.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Style;
    use crate::geometry::Vec2;

    fn element(x: f32) -> Element {
        Element::rectangle(Vec2::new(x, 0.0), Vec2::new(10.0, 10.0), Style::default())
    }

    #[test]
    fn add_undo_redo_round_trip() {
        let mut doc = Document::new("test");
        let mut history = History::default();
        let el = element(0.0);
        let id = el.id;
        doc.add(el.clone());
        history.record(Command::Add { elements: vec![el] }, "draw", None);
        assert!(doc.contains(id));

        history.undo(&mut doc).unwrap();
        assert!(!doc.contains(id));
        assert!(history.can_redo());

        history.redo(&mut doc).unwrap();
        assert!(doc.contains(id));
    }

    #[test]
    fn remove_undo_restores_original_order() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(10.0));
        let c = doc.add(element(20.0));
        let removed = doc.remove_ids(&HashSet::from([a, c]));
        let mut history = History::default();
        history.record(Command::Remove { entries: removed }, "delete", None);
        assert_eq!(doc.order_ids(), vec![b]);

        history.undo(&mut doc).unwrap();
        assert_eq!(doc.order_ids(), vec![a, b, c]);
    }

    #[test]
    fn replace_commands_merge_within_window() {
        let mut doc = Document::new("test");
        let original = element(0.0);
        let id = doc.add(original.clone());
        let mut history = History::default();

        let mut first = doc.find(id).unwrap().clone();
        first.x = 5.0;
        doc.replace(first.clone());
        history.record(
            Command::Replace {
                before: vec![original.clone()],
                after: vec![first.clone()],
            },
            "style",
            Some(MergeKey { id, field: "x" }),
        );

        let mut second = first.clone();
        second.x = 9.0;
        doc.replace(second.clone());
        history.record(
            Command::Replace {
                before: vec![first.clone()],
                after: vec![second.clone()],
            },
            "style",
            Some(MergeKey { id, field: "x" }),
        );

        assert_eq!(history.depth(), 1);
        history.undo(&mut doc).unwrap();
        assert_eq!(doc.find(id).unwrap().x, 0.0);
    }

    #[test]
    fn new_edit_clears_redo() {
        let mut doc = Document::new("test");
        let mut history = History::default();
        let first = element(0.0);
        doc.add(first.clone());
        history.record(
            Command::Add {
                elements: vec![first],
            },
            "draw",
            None,
        );
        history.undo(&mut doc);
        assert!(history.can_redo());

        let second = element(30.0);
        doc.add(second.clone());
        history.record(
            Command::Add {
                elements: vec![second],
            },
            "draw",
            None,
        );
        assert!(!history.can_redo());
    }

    #[test]
    fn order_undo_restores_z_order() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(10.0));
        let before = doc.order_ids();
        doc.reorder_to(&[b, a]);
        let after = doc.order_ids();
        let mut history = History::default();
        history.record(Command::Order { before, after }, "reorder", None);
        history.undo(&mut doc).unwrap();
        assert_eq!(doc.order_ids(), vec![a, b]);
    }

    #[test]
    fn stack_is_bounded() {
        let mut history = History::new(2);
        let mut doc = Document::new("test");
        for i in 0..5 {
            let el = element(i as f32);
            doc.add(el.clone());
            history.record(Command::Add { elements: vec![el] }, "draw", None);
        }
        assert_eq!(history.depth(), 2);
    }
}
