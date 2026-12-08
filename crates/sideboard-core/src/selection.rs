use crate::document::Document;
use crate::geometry::{Rect, Vec2};
use std::collections::BTreeSet;
use std::collections::BTreeSet as Set;
use uuid::Uuid;

/// The current selection. Not serialized; selection is transient UI state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    ids: Set<Uuid>,
    primary: Option<Uuid>,
}

impl Selection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, id: Uuid) {
        self.ids.insert(id);
        self.primary = Some(id);
    }

    pub fn extend<I: IntoIterator<Item = Uuid>>(&mut self, ids: I) {
        for id in ids {
            self.ids.insert(id);
            self.primary = Some(id);
        }
    }

    pub fn set<I: IntoIterator<Item = Uuid>>(&mut self, ids: I) {
        self.ids.clear();
        self.primary = None;
        self.extend(ids);
    }

    pub fn remove(&mut self, id: Uuid) {
        if self.ids.remove(&id) && self.primary == Some(id) {
            self.primary = self.ids.iter().next_back().copied();
        }
    }

    pub fn toggle(&mut self, id: Uuid) {
        if self.ids.contains(&id) {
            self.remove(id);
        } else {
            self.insert(id);
        }
    }

    pub fn clear(&mut self) {
        self.ids.clear();
        self.primary = None;
    }

    pub fn contains(&self, id: Uuid) -> bool {
        self.ids.contains(&id)
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Uuid> {
        self.ids.iter()
    }

    pub fn ids(&self) -> Vec<Uuid> {
        self.ids.iter().copied().collect()
    }

    pub fn as_set(&self) -> &BTreeSet<Uuid> {
        &self.ids
    }

    pub fn primary(&self) -> Option<Uuid> {
        self.primary
    }

    pub fn single(&self) -> Option<Uuid> {
        if self.ids.len() == 1 {
            self.ids.iter().next().copied()
        } else {
            None
        }
    }

    pub fn retain_existing(&mut self, document: &Document) {
        self.ids.retain(|id| document.contains(*id));
        if let Some(primary) = self.primary {
            if !self.ids.contains(&primary) {
                self.primary = self.ids.iter().next_back().copied();
            }
        }
    }

    pub fn bounds(&self, document: &Document) -> Option<Rect> {
        document.selection_bounds(self)
    }
}

/// A resize handle on a selection frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    NorthWest,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    Rotate,
}

impl Handle {
    pub const RESIZE: [Handle; 8] = [
        Handle::NorthWest,
        Handle::North,
        Handle::NorthEast,
        Handle::East,
        Handle::SouthEast,
        Handle::South,
        Handle::SouthWest,
        Handle::West,
    ];

    pub fn is_corner(self) -> bool {
        matches!(
            self,
            Handle::NorthWest | Handle::NorthEast | Handle::SouthWest | Handle::SouthEast
        )
    }

    /// Whether this handle changes the local X / Y size.
    pub fn axes(self) -> (bool, bool) {
        let x = matches!(
            self,
            Handle::NorthWest
                | Handle::NorthEast
                | Handle::SouthWest
                | Handle::SouthEast
                | Handle::East
                | Handle::West
        );
        let y = matches!(
            self,
            Handle::NorthWest
                | Handle::NorthEast
                | Handle::SouthWest
                | Handle::SouthEast
                | Handle::North
                | Handle::South
        );
        (x, y)
    }

    /// The fixed local-space point used as the resize anchor.
    pub fn anchor_local(self, width: f32, height: f32) -> Vec2 {
        match self {
            Handle::NorthWest => Vec2::new(width, height),
            Handle::North => Vec2::new(width * 0.5, height),
            Handle::NorthEast => Vec2::new(0.0, height),
            Handle::East => Vec2::new(0.0, height * 0.5),
            Handle::SouthEast => Vec2::ZERO,
            Handle::South => Vec2::new(width * 0.5, 0.0),
            Handle::SouthWest => Vec2::new(width, 0.0),
            Handle::West => Vec2::new(width, height * 0.5),
            Handle::Rotate => Vec2::new(width * 0.5, height * 0.5),
        }
    }
}

/// The geometry of the current selection's bounding frame.
#[derive(Clone, Debug)]
pub struct SelectionFrame {
    /// Ordered north-west, north-east, south-east, south-west in world space.
    pub corners: [Vec2; 4],
    pub rotation: f32,
    pub center: Vec2,
    /// Set when exactly one element is selected; its frame rotates with it.
    pub single: Option<Uuid>,
}

impl SelectionFrame {
    pub fn from_document(document: &Document, selection: &Selection) -> Option<Self> {
        if let Some(id) = selection.single() {
            let element = document.find(id)?;
            return Some(Self {
                corners: element.corners(),
                rotation: element.rotation,
                center: element.center(),
                single: Some(id),
            });
        }
        let bounds = selection.bounds(document)?;
        Some(Self {
            corners: bounds.corners(),
            rotation: 0.0,
            center: bounds.center(),
            single: None,
        })
    }

    pub fn north_west(&self) -> Vec2 {
        self.corners[0]
    }

    pub fn north_east(&self) -> Vec2 {
        self.corners[1]
    }

    pub fn south_east(&self) -> Vec2 {
        self.corners[2]
    }

    pub fn south_west(&self) -> Vec2 {
        self.corners[3]
    }

    pub fn top_mid(&self) -> Vec2 {
        (self.corners[0] + self.corners[1]) * 0.5
    }

    pub fn handle_position(&self, handle: Handle) -> Vec2 {
        match handle {
            Handle::NorthWest => self.north_west(),
            Handle::North => (self.north_west() + self.north_east()) * 0.5,
            Handle::NorthEast => self.north_east(),
            Handle::East => (self.north_east() + self.south_east()) * 0.5,
            Handle::SouthEast => self.south_east(),
            Handle::South => (self.south_east() + self.south_west()) * 0.5,
            Handle::SouthWest => self.south_west(),
            Handle::West => (self.south_west() + self.north_west()) * 0.5,
            Handle::Rotate => self.rotation_handle(32.0),
        }
    }

    pub fn rotation_handle(&self, offset: f32) -> Vec2 {
        let top = self.top_mid();
        let direction = (top - self.center).normalized();
        top + direction * offset
    }

    pub fn local_to_world(&self, local: Vec2) -> Vec2 {
        let half = Vec2::new(
            (self.corners[1] - self.corners[0]).length() * 0.5,
            (self.corners[3] - self.corners[0]).length() * 0.5,
        );
        let local_center = half;
        self.center + (local - local_center).rotated(self.rotation)
    }

    pub fn size(&self) -> Vec2 {
        Vec2::new(
            (self.corners[1] - self.corners[0]).length(),
            (self.corners[3] - self.corners[0]).length(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Element, Style};

    fn doc_with_rect(rotation: f32) -> (Document, Uuid) {
        let mut doc = Document::new("test");
        let mut element = Element::rectangle(
            Vec2::new(100.0, 100.0),
            Vec2::new(200.0, 100.0),
            Style::default(),
        );
        element.rotation = rotation;
        let id = doc.add(element);
        (doc, id)
    }

    #[test]
    fn selection_insert_toggle_and_primary() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let mut selection = Selection::new();
        selection.insert(a);
        selection.extend([b]);
        assert_eq!(selection.len(), 2);
        assert_eq!(selection.primary(), Some(b));
        selection.toggle(a);
        assert!(!selection.contains(a));
        selection.clear();
        assert!(selection.is_empty());
    }

    #[test]
    fn single_selection_frame_follows_rotation() {
        let (doc, id) = doc_with_rect(std::f32::consts::FRAC_PI_2);
        let mut selection = Selection::new();
        selection.insert(id);
        let frame = SelectionFrame::from_document(&doc, &selection).unwrap();
        assert_eq!(frame.single, Some(id));
        let size = frame.size();
        assert!((size.x - 200.0).abs() < 1e-3);
        assert!((size.y - 100.0).abs() < 1e-3);
        let top = frame.handle_position(Handle::North);
        assert!((top.x - 250.0).abs() < 1e-3);
        assert!((top.y - 150.0).abs() < 1e-3);
    }

    #[test]
    fn multi_selection_frame_is_axis_aligned() {
        let mut doc = Document::new("test");
        let a = doc.add(Element::rectangle(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 10.0),
            Style::default(),
        ));
        let b = doc.add(Element::rectangle(
            Vec2::new(90.0, 40.0),
            Vec2::new(20.0, 20.0),
            Style::default(),
        ));
        let mut selection = Selection::new();
        selection.extend([a, b]);
        let frame = SelectionFrame::from_document(&doc, &selection).unwrap();
        assert!(frame.single.is_none());
        assert_eq!(frame.corners[0], Vec2::new(0.0, 0.0));
        assert_eq!(frame.corners[2], Vec2::new(110.0, 60.0));
        assert_eq!(frame.rotation, 0.0);
    }

    #[test]
    fn handle_anchors_are_opposite_the_dragged_edge() {
        assert_eq!(
            Handle::NorthWest.anchor_local(10.0, 20.0),
            Vec2::new(10.0, 20.0)
        );
        assert_eq!(Handle::SouthEast.anchor_local(10.0, 20.0), Vec2::ZERO);
        assert_eq!(Handle::East.anchor_local(10.0, 20.0), Vec2::new(0.0, 10.0));
    }
}
