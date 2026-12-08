use crate::geometry::{Rect, Vec2};
use serde::{Deserialize, Serialize};

pub const MIN_ZOOM: f32 = 0.05;
pub const MAX_ZOOM: f32 = 8.0;

fn default_zoom() -> f32 {
    1.0
}

/// A view onto the infinite canvas.
///
/// `position` is the world coordinate shown at the viewport center. Viewport
/// dimensions are supplied per operation so the same camera works at any
/// window size and can be persisted without display-specific data.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub position: Vec2,
    #[serde(default = "default_zoom")]
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl Camera {
    pub fn new(position: Vec2, zoom: f32) -> Self {
        Self {
            position,
            zoom: clamp_zoom(zoom),
        }
    }

    pub fn world_to_screen(&self, world: Vec2, viewport_center: Vec2) -> Vec2 {
        viewport_center + (world - self.position) * self.zoom
    }

    pub fn screen_to_world(&self, screen: Vec2, viewport_center: Vec2) -> Vec2 {
        self.position + (screen - viewport_center) / self.zoom
    }

    pub fn pan_by_screen(&mut self, delta_screen: Vec2) {
        self.position -= delta_screen / self.zoom;
    }

    pub fn pan_by_world(&mut self, delta_world: Vec2) {
        self.position -= delta_world;
    }

    /// Change zoom while keeping `screen_anchor` over the same world point.
    pub fn zoom_around(&mut self, screen_anchor: Vec2, viewport_center: Vec2, new_zoom: f32) {
        let anchor_world = self.screen_to_world(screen_anchor, viewport_center);
        self.zoom = clamp_zoom(new_zoom);
        self.position = anchor_world - (screen_anchor - viewport_center) / self.zoom;
    }

    pub fn zoom_by_factor(&mut self, screen_anchor: Vec2, viewport_center: Vec2, factor: f32) {
        self.zoom_around(screen_anchor, viewport_center, self.zoom * factor);
    }

    pub fn zoom_to(&mut self, screen_anchor: Vec2, viewport_center: Vec2, zoom: f32) {
        self.zoom_around(screen_anchor, viewport_center, zoom);
    }

    pub fn visible_world(&self, viewport_center: Vec2, viewport_size: Vec2) -> Rect {
        let half = viewport_size * 0.5 / self.zoom;
        Rect {
            min: self.position - half,
            max: self.position + half,
        }
    }

    /// Frame `bounds` in a viewport of `viewport_size` with `padding` screen pixels.
    pub fn fit(bounds: Rect, viewport_size: Vec2, padding: f32) -> Self {
        let available = viewport_size - Vec2::splat(padding * 2.0);
        let width = bounds.width().max(1.0);
        let height = bounds.height().max(1.0);
        let zoom = (available.x / width)
            .min(available.y / height)
            .clamp(MIN_ZOOM, MAX_ZOOM);
        Self {
            position: bounds.center(),
            zoom,
        }
    }
}

fn clamp_zoom(zoom: f32) -> f32 {
    if zoom.is_finite() {
        zoom.clamp(MIN_ZOOM, MAX_ZOOM)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn world_screen_round_trip() {
        let camera = Camera::new(Vec2::new(100.0, -50.0), 2.0);
        let center = Vec2::new(400.0, 300.0);
        let world = Vec2::new(120.0, 10.0);
        let screen = camera.world_to_screen(world, center);
        assert_eq!(screen, Vec2::new(440.0, 420.0));
        assert_eq!(camera.screen_to_world(screen, center), world);
    }

    #[test]
    fn zooming_keeps_world_point_under_cursor() {
        let mut camera = Camera::new(Vec2::new(10.0, 20.0), 1.0);
        let center = Vec2::new(500.0, 400.0);
        let cursor = Vec2::new(650.0, 350.0);
        let before = camera.screen_to_world(cursor, center);
        camera.zoom_by_factor(cursor, center, 1.75);
        let after = camera.screen_to_world(cursor, center);
        assert!(close(before.x, after.x) && close(before.y, after.y));
        assert!(close(camera.zoom, 1.75));
    }

    #[test]
    fn panning_moves_world_opposite_to_pointer() {
        let mut camera = Camera::new(Vec2::ZERO, 2.0);
        camera.pan_by_screen(Vec2::new(20.0, -10.0));
        assert_eq!(camera.position, Vec2::new(-10.0, 5.0));
    }

    #[test]
    fn fit_centers_and_clamps() {
        let bounds = Rect::from_min_size(Vec2::new(0.0, 0.0), Vec2::new(100.0, 50.0));
        let camera = Camera::fit(bounds, Vec2::new(500.0, 500.0), 50.0);
        assert_eq!(camera.position, Vec2::new(50.0, 25.0));
        assert!(close(camera.zoom, 4.0));
    }

    #[test]
    fn zoom_is_clamped_to_safe_range() {
        let mut camera = Camera::default();
        camera.zoom_to(Vec2::ZERO, Vec2::ZERO, 1000.0);
        assert_eq!(camera.zoom, MAX_ZOOM);
        camera.zoom_to(Vec2::ZERO, Vec2::ZERO, 0.0);
        assert_eq!(camera.zoom, MIN_ZOOM);
    }
}
