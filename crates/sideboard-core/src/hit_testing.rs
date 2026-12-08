use crate::document::Document;
use crate::element::Element;
use crate::geometry::{Rect, Vec2};
use uuid::Uuid;

/// Topmost element under `world`, with a world-space `tolerance`.
pub fn topmost_at(document: &Document, world: Vec2, tolerance: f32) -> Option<&Element> {
    document
        .elements
        .iter()
        .rev()
        .find(|element| element.hit_test(world, tolerance))
}

pub fn topmost_id(document: &Document, world: Vec2, tolerance: f32) -> Option<Uuid> {
    topmost_at(document, world, tolerance).map(|element| element.id)
}

/// Elements whose world-space axis-aligned bounds intersect `rect`, in
/// document order.
pub fn ids_intersecting(document: &Document, rect: Rect) -> Vec<Uuid> {
    document
        .elements
        .iter()
        .filter(|element| element.axis_aligned_bounds().intersects(rect))
        .map(|element| element.id)
        .collect()
}

/// Elements fully contained by `rect`, in document order.
pub fn ids_contained_by(document: &Document, rect: Rect) -> Vec<Uuid> {
    document
        .elements
        .iter()
        .filter(|element| rect.contains_rect(element.axis_aligned_bounds()))
        .map(|element| element.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Element, Style};

    #[test]
    fn topmost_respects_z_order() {
        let mut doc = Document::new("test");
        let lower = doc.add(Element::rectangle(
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 100.0),
            Style::default(),
        ));
        let upper = doc.add(Element::rectangle(
            Vec2::new(10.0, 10.0),
            Vec2::new(50.0, 50.0),
            Style::default(),
        ));
        assert_eq!(topmost_id(&doc, Vec2::new(20.0, 20.0), 0.0), Some(upper));
        assert_eq!(topmost_id(&doc, Vec2::new(2.0, 2.0), 0.0), Some(lower));
        assert_eq!(topmost_id(&doc, Vec2::new(500.0, 500.0), 0.0), None);
    }

    #[test]
    fn marquee_intersects_rotated_bounds() {
        let mut doc = Document::new("test");
        let mut element = Element::rectangle(
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 20.0),
            Style::default(),
        );
        element.rotation = std::f32::consts::FRAC_PI_2;
        let id = doc.add(element);
        let ids = ids_intersecting(
            &doc,
            Rect::from_min_size(Vec2::new(-80.0, -80.0), Vec2::new(200.0, 200.0)),
        );
        assert_eq!(ids, vec![id]);
    }
}
