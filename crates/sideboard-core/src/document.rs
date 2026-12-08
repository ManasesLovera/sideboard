use crate::camera::Camera;
use crate::element::{Element, MIN_ELEMENT_SIZE};
use crate::geometry::{Rect, Vec2};
use crate::selection::Selection;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Metadata {
    #[serde(default = "now_unix")]
    pub created_at: i64,
    #[serde(default = "now_unix")]
    pub updated_at: i64,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

impl Default for Metadata {
    fn default() -> Self {
        let now = now_unix();
        Self {
            created_at: now,
            updated_at: now,
            description: String::new(),
            tags: Vec::new(),
        }
    }
}

/// A whiteboard document. The vector order of `elements` is the z-order:
/// later elements paint on top and are hit-tested first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub elements: Vec<Element>,
    #[serde(default)]
    pub camera: Camera,
    #[serde(default)]
    pub metadata: Metadata,
}

impl Document {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            elements: Vec::new(),
            camera: Camera::default(),
            metadata: Metadata::default(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    pub fn touch(&mut self) {
        self.metadata.updated_at = now_unix();
    }

    pub fn rename(&mut self, name: impl Into<String>) {
        self.name = name.into();
        self.touch();
    }

    pub fn find(&self, id: Uuid) -> Option<&Element> {
        self.elements.iter().find(|element| element.id == id)
    }

    pub fn find_mut(&mut self, id: Uuid) -> Option<&mut Element> {
        self.elements.iter_mut().find(|element| element.id == id)
    }

    pub fn index_of(&self, id: Uuid) -> Option<usize> {
        self.elements.iter().position(|element| element.id == id)
    }

    pub fn contains(&self, id: Uuid) -> bool {
        self.index_of(id).is_some()
    }

    pub fn add(&mut self, element: Element) -> Uuid {
        let id = element.id;
        self.elements.push(element);
        self.touch();
        id
    }

    pub fn replace(&mut self, element: Element) -> bool {
        if let Some(existing) = self.find_mut(element.id) {
            *existing = element;
            self.touch();
            true
        } else {
            false
        }
    }

    /// Remove elements by id. Returns `(original_index, element)` pairs in
    /// ascending index order, suitable for undo re-insertion.
    pub fn remove_ids(&mut self, ids: &HashSet<Uuid>) -> Vec<(usize, Element)> {
        let mut removed = Vec::new();
        let mut kept = Vec::with_capacity(self.elements.len());
        for (index, element) in std::mem::take(&mut self.elements).into_iter().enumerate() {
            if ids.contains(&element.id) {
                removed.push((index, element));
            } else {
                kept.push(element);
            }
        }
        self.elements = kept;
        if !removed.is_empty() {
            self.touch();
        }
        removed
    }

    pub fn remove_selection(&mut self, selection: &Selection) -> Vec<(usize, Element)> {
        let ids: HashSet<Uuid> = selection.iter().copied().collect();
        self.remove_ids(&ids)
    }

    pub fn content_bounds(&self) -> Option<Rect> {
        let mut iter = self.elements.iter();
        let first = iter.next()?.axis_aligned_bounds();
        Some(iter.fold(first, |bounds, element| {
            bounds.union(element.axis_aligned_bounds())
        }))
    }

    pub fn bounds_of(&self, ids: impl Iterator<Item = Uuid>) -> Option<Rect> {
        let mut bounds: Option<Rect> = None;
        for id in ids {
            if let Some(element) = self.find(id) {
                let element_bounds = element.axis_aligned_bounds();
                bounds = Some(match bounds {
                    Some(existing) => existing.union(element_bounds),
                    None => element_bounds,
                });
            }
        }
        bounds
    }

    pub fn selection_bounds(&self, selection: &Selection) -> Option<Rect> {
        self.bounds_of(selection.iter().copied())
    }

    pub fn order_ids(&self) -> Vec<Uuid> {
        self.elements.iter().map(|element| element.id).collect()
    }

    pub fn reorder_to(&mut self, ids: &[Uuid]) {
        let original = std::mem::take(&mut self.elements);
        let original_order: Vec<Uuid> = original.iter().map(|element| element.id).collect();
        let mut by_id: HashMap<Uuid, Element> = original
            .into_iter()
            .map(|element| (element.id, element))
            .collect();
        let mut result = Vec::with_capacity(by_id.len());
        for id in ids {
            if let Some(element) = by_id.remove(id) {
                result.push(element);
            }
        }
        // Restore any element not mentioned in `ids` in its previous order.
        for id in original_order {
            if let Some(element) = by_id.remove(&id) {
                result.push(element);
            }
        }
        self.elements = result;
        self.touch();
    }

    pub fn raise(&mut self, ids: &HashSet<Uuid>) -> bool {
        let selected: Vec<bool> = self
            .elements
            .iter()
            .map(|element| ids.contains(&element.id))
            .collect();
        let mut changed = false;
        for index in (0..self.elements.len().saturating_sub(1)).rev() {
            if selected[index] && !selected[index + 1] {
                self.elements.swap(index, index + 1);
                changed = true;
            }
        }
        if changed {
            self.touch();
        }
        changed
    }

    pub fn lower(&mut self, ids: &HashSet<Uuid>) -> bool {
        let selected: Vec<bool> = self
            .elements
            .iter()
            .map(|element| ids.contains(&element.id))
            .collect();
        let mut changed = false;
        for index in 1..self.elements.len() {
            if selected[index] && !selected[index - 1] {
                self.elements.swap(index, index - 1);
                changed = true;
            }
        }
        if changed {
            self.touch();
        }
        changed
    }

    pub fn bring_to_front(&mut self, ids: &HashSet<Uuid>) -> bool {
        let total = self.elements.len();
        let mut unselected = Vec::with_capacity(total);
        let mut selected = Vec::new();
        for element in std::mem::take(&mut self.elements) {
            if ids.contains(&element.id) {
                selected.push(element);
            } else {
                unselected.push(element);
            }
        }
        let changed = !selected.is_empty() && selected.len() != total;
        unselected.extend(selected);
        self.elements = unselected;
        if changed {
            self.touch();
        }
        changed
    }

    pub fn send_to_back(&mut self, ids: &HashSet<Uuid>) -> bool {
        let total = self.elements.len();
        let mut selected = Vec::new();
        let mut unselected = Vec::with_capacity(total);
        for element in std::mem::take(&mut self.elements) {
            if ids.contains(&element.id) {
                selected.push(element);
            } else {
                unselected.push(element);
            }
        }
        let changed = !selected.is_empty() && selected.len() != total;
        selected.extend(unselected);
        self.elements = selected;
        if changed {
            self.touch();
        }
        changed
    }

    /// Assign every existing selected element to a fresh group.
    pub fn group(&mut self, ids: &[Uuid]) -> Option<Uuid> {
        let group_id = Uuid::new_v4();
        let id_set: HashSet<Uuid> = ids.iter().copied().collect();
        let mut count = 0;
        for element in &mut self.elements {
            if id_set.contains(&element.id) {
                element.group = Some(group_id);
                count += 1;
            }
        }
        if count >= 2 {
            self.touch();
            Some(group_id)
        } else {
            None
        }
    }

    pub fn ungroup(&mut self, ids: &[Uuid]) -> bool {
        let id_set: HashSet<Uuid> = ids.iter().copied().collect();
        let mut changed = false;
        for element in &mut self.elements {
            if id_set.contains(&element.id) && element.group.is_some() {
                element.group = None;
                changed = true;
            }
        }
        if changed {
            self.touch();
        }
        changed
    }

    pub fn group_members(&self, group: Uuid) -> Vec<Uuid> {
        self.elements
            .iter()
            .filter(|element| element.group == Some(group))
            .map(|element| element.id)
            .collect()
    }

    /// Clone selected elements with new element ids, remapped group ids, and a
    /// world-space offset. Used for copy/paste and duplicate.
    pub fn duplicate_elements(&self, ids: &HashSet<Uuid>, offset: Vec2) -> Vec<Element> {
        let mut group_map: HashMap<Uuid, Uuid> = HashMap::new();
        let mut result = Vec::new();
        for element in &self.elements {
            if !ids.contains(&element.id) {
                continue;
            }
            let mut clone = element.clone();
            clone.id = Uuid::new_v4();
            clone.translate(offset);
            if let Some(group) = element.group {
                let mapped = *group_map.entry(group).or_insert_with(Uuid::new_v4);
                clone.group = Some(mapped);
            }
            result.push(clone);
        }
        result
    }

    /// Deep-copy a document with a new identity and fresh element ids.
    pub fn duplicated(&self, name: impl Into<String>) -> Self {
        let mut group_map: HashMap<Uuid, Uuid> = HashMap::new();
        let elements = self
            .elements
            .iter()
            .map(|element| {
                let mut clone = element.clone();
                clone.id = Uuid::new_v4();
                if let Some(group) = element.group {
                    clone.group = Some(*group_map.entry(group).or_insert_with(Uuid::new_v4));
                }
                clone
            })
            .collect();
        let now = now_unix();
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            elements,
            camera: self.camera,
            metadata: Metadata {
                created_at: now,
                updated_at: now,
                description: self.metadata.description.clone(),
                tags: self.metadata.tags.clone(),
            },
        }
    }

    pub fn normalize_sizes(&mut self) {
        for element in &mut self.elements {
            if !element.w.is_finite() || !element.h.is_finite() {
                element.w = MIN_ELEMENT_SIZE;
                element.h = MIN_ELEMENT_SIZE;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Style;

    fn element(x: f32) -> Element {
        Element::rectangle(Vec2::new(x, 0.0), Vec2::new(10.0, 10.0), Style::default())
    }

    #[test]
    fn insertion_order_controls_z_order() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(10.0));
        assert_eq!(doc.order_ids(), vec![a, b]);
        assert_eq!(doc.elements.last().unwrap().id, b);
    }

    #[test]
    fn remove_returns_original_indices() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(10.0));
        let c = doc.add(element(20.0));
        let ids = HashSet::from([a, c]);
        let removed = doc.remove_ids(&ids);
        assert_eq!(removed.len(), 2);
        assert_eq!(removed[0].0, 0);
        assert_eq!(removed[1].0, 2);
        assert_eq!(doc.elements.len(), 1);
        assert_eq!(doc.elements[0].id, b);
    }

    #[test]
    fn content_bounds_cover_all_elements() {
        let mut doc = Document::new("test");
        doc.add(element(0.0));
        doc.add(element(100.0));
        let bounds = doc.content_bounds().unwrap();
        assert_eq!(bounds.min, Vec2::new(0.0, 0.0));
        assert_eq!(bounds.max, Vec2::new(110.0, 10.0));
    }

    #[test]
    fn grouping_assigns_a_shared_id() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(20.0));
        let group = doc.group(&[a, b]).unwrap();
        assert_eq!(doc.group_members(group), vec![a, b]);
        assert!(doc.ungroup(&[a]));
        assert!(doc.find(a).unwrap().group.is_none());
        assert_eq!(doc.find(b).unwrap().group, Some(group));
    }

    #[test]
    fn ordering_operations_move_selection() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(10.0));
        let c = doc.add(element(20.0));
        let ids = HashSet::from([a]);
        assert!(doc.raise(&ids));
        assert_eq!(doc.order_ids(), vec![b, a, c]);
        assert!(doc.bring_to_front(&ids));
        assert_eq!(doc.order_ids(), vec![b, c, a]);
        assert!(doc.send_to_back(&ids));
        assert_eq!(doc.order_ids(), vec![a, b, c]);
        assert!(doc.lower(&HashSet::from([c])));
        assert_eq!(doc.order_ids(), vec![a, c, b]);
    }

    #[test]
    fn duplication_creates_new_ids_and_groups() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(20.0));
        doc.group(&[a, b]);
        let copies = doc.duplicate_elements(&HashSet::from([a, b]), Vec2::new(5.0, 5.0));
        assert_eq!(copies.len(), 2);
        assert_ne!(copies[0].id, a);
        assert_ne!(copies[0].group, doc.find(a).unwrap().group);
        assert_eq!(copies[0].group, copies[1].group);
        assert_eq!(copies[0].pos(), Vec2::new(5.0, 5.0));

        let full = doc.duplicated("copy");
        assert_ne!(full.id, doc.id);
        assert_eq!(full.name, "copy");
        assert_ne!(full.elements[0].id, doc.elements[0].id);
    }

    #[test]
    fn reorder_to_accepts_partial_lists() {
        let mut doc = Document::new("test");
        let a = doc.add(element(0.0));
        let b = doc.add(element(10.0));
        doc.reorder_to(&[b]);
        assert_eq!(doc.elements[0].id, b);
        assert!(doc.elements.iter().any(|element| element.id == a));
    }
}
