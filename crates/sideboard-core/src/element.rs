use crate::color::Rgba;
use crate::geometry::{Rect, Vec2, distance_point_to_segment, rotate_around};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MIN_ELEMENT_SIZE: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FillStyle {
    #[default]
    None,
    Solid,
    Hachure,
    CrossHatch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LineStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontFamily {
    #[default]
    Sans,
    Mono,
    /// Drawn with the application's handwriting-style fallback (see docs).
    Hand,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontWeight {
    #[default]
    Normal,
    Bold,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Arrowhead {
    #[default]
    None,
    Triangle,
    Barb,
    Dot,
}

/// Visual properties shared by every element type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    #[serde(default = "default_stroke")]
    pub stroke: Rgba,
    #[serde(default = "default_background")]
    pub background: Rgba,
    #[serde(default = "default_stroke_width")]
    pub stroke_width: f32,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default)]
    pub fill: FillStyle,
    #[serde(default = "default_corner_radius")]
    pub corner_radius: f32,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default)]
    pub font_family: FontFamily,
    #[serde(default)]
    pub font_weight: FontWeight,
    #[serde(default)]
    pub text_align: TextAlign,
    #[serde(default)]
    pub line_style: LineStyle,
    #[serde(default)]
    pub arrow_start: Arrowhead,
    #[serde(default)]
    pub arrow_end: Arrowhead,
}

fn default_stroke() -> Rgba {
    Rgba::rgb(30, 30, 30)
}
fn default_background() -> Rgba {
    Rgba::rgb(165, 216, 255)
}
fn default_stroke_width() -> f32 {
    2.0
}
fn default_opacity() -> f32 {
    1.0
}
fn default_corner_radius() -> f32 {
    10.0
}
fn default_font_size() -> f32 {
    20.0
}

impl Default for Style {
    fn default() -> Self {
        Self {
            stroke: default_stroke(),
            background: default_background(),
            stroke_width: default_stroke_width(),
            opacity: default_opacity(),
            fill: FillStyle::Solid,
            corner_radius: default_corner_radius(),
            font_size: default_font_size(),
            font_family: FontFamily::Sans,
            font_weight: FontWeight::Normal,
            text_align: TextAlign::Left,
            line_style: LineStyle::Solid,
            arrow_start: Arrowhead::None,
            arrow_end: Arrowhead::Triangle,
        }
    }
}

impl Style {
    pub fn text_default(font_size: f32) -> Self {
        Self {
            stroke: default_stroke(),
            background: Rgba::TRANSPARENT,
            stroke_width: 1.0,
            fill: FillStyle::None,
            font_size,
            ..Self::default()
        }
    }
}

/// The payload for a typed element. Geometry is stored in the element's local,
/// unrotated space from `(0, 0)` to `(width, height)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ElementKind {
    Rectangle,
    Ellipse,
    Diamond,
    Line {
        #[serde(default)]
        points: Vec<Vec2>,
    },
    Arrow {
        #[serde(default)]
        points: Vec<Vec2>,
    },
    Freehand {
        #[serde(default)]
        points: Vec<Vec2>,
    },
    Text {
        #[serde(default)]
        text: String,
    },
    Image {
        #[serde(default)]
        mime: String,
        #[serde(default)]
        data: String,
        #[serde(default)]
        name: String,
    },
    Frame {
        #[serde(default)]
        name: String,
    },
    Mermaid {
        #[serde(default)]
        source: String,
    },
}

impl ElementKind {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Rectangle => "rectangle",
            Self::Ellipse => "ellipse",
            Self::Diamond => "diamond",
            Self::Line { .. } => "line",
            Self::Arrow { .. } => "arrow",
            Self::Freehand { .. } => "freehand",
            Self::Text { .. } => "text",
            Self::Image { .. } => "image",
            Self::Frame { .. } => "frame",
            Self::Mermaid { .. } => "mermaid",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub id: Uuid,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default)]
    pub style: Style,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub group: Option<Uuid>,
    pub kind: ElementKind,
}

impl Element {
    pub fn new(kind: ElementKind, pos: Vec2, size: Vec2, style: Style) -> Self {
        Self {
            id: Uuid::new_v4(),
            x: pos.x,
            y: pos.y,
            w: size.x.max(MIN_ELEMENT_SIZE),
            h: size.y.max(MIN_ELEMENT_SIZE),
            rotation: 0.0,
            style,
            locked: false,
            group: None,
            kind,
        }
    }

    pub fn rectangle(pos: Vec2, size: Vec2, style: Style) -> Self {
        Self::new(ElementKind::Rectangle, pos, size, style)
    }

    pub fn ellipse(pos: Vec2, size: Vec2, style: Style) -> Self {
        Self::new(ElementKind::Ellipse, pos, size, style)
    }

    pub fn diamond(pos: Vec2, size: Vec2, style: Style) -> Self {
        Self::new(ElementKind::Diamond, pos, size, style)
    }

    pub fn line(points_world: &[Vec2], style: Style) -> Self {
        Self::polyline(
            ElementKind::Line { points: Vec::new() },
            points_world,
            style,
        )
    }

    pub fn arrow(points_world: &[Vec2], style: Style) -> Self {
        Self::polyline(
            ElementKind::Arrow { points: Vec::new() },
            points_world,
            style,
        )
    }

    pub fn freehand(points_world: &[Vec2], style: Style) -> Self {
        Self::polyline(
            ElementKind::Freehand { points: Vec::new() },
            points_world,
            style,
        )
    }

    fn polyline(kind: ElementKind, points_world: &[Vec2], style: Style) -> Self {
        let (min, max) = bounds_of_points(points_world);
        let size = Vec2::new(
            (max.x - min.x).max(MIN_ELEMENT_SIZE),
            (max.y - min.y).max(MIN_ELEMENT_SIZE),
        );
        let local: Vec<Vec2> = points_world.iter().map(|p| *p - min).collect();
        Self::new(
            match kind {
                ElementKind::Line { .. } => ElementKind::Line { points: local },
                ElementKind::Arrow { .. } => ElementKind::Arrow { points: local },
                ElementKind::Freehand { .. } => ElementKind::Freehand { points: local },
                other => other,
            },
            min,
            size,
            style,
        )
    }

    pub fn new_text(pos: Vec2, text: impl Into<String>, font_size: f32, style: Style) -> Self {
        let text = text.into();
        let estimated_width = (text.chars().count() as f32 * font_size * 0.6).max(40.0);
        Self::new(
            ElementKind::Text { text },
            pos,
            Vec2::new(estimated_width, font_size * 1.3),
            style,
        )
    }

    pub fn image(
        pos: Vec2,
        size: Vec2,
        mime: impl Into<String>,
        data: impl Into<String>,
        name: impl Into<String>,
        style: Style,
    ) -> Self {
        Self::new(
            ElementKind::Image {
                mime: mime.into(),
                data: data.into(),
                name: name.into(),
            },
            pos,
            size,
            style,
        )
    }

    pub fn frame(pos: Vec2, size: Vec2, name: impl Into<String>, style: Style) -> Self {
        Self::new(ElementKind::Frame { name: name.into() }, pos, size, style)
    }

    pub fn mermaid(pos: Vec2, size: Vec2, source: impl Into<String>, style: Style) -> Self {
        Self::new(
            ElementKind::Mermaid {
                source: source.into(),
            },
            pos,
            size,
            style,
        )
    }

    pub fn pos(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    pub fn size(&self) -> Vec2 {
        Vec2::new(self.w, self.h)
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    pub fn local_center(&self) -> Vec2 {
        Vec2::new(self.w * 0.5, self.h * 0.5)
    }

    pub fn set_pos(&mut self, pos: Vec2) {
        self.x = pos.x;
        self.y = pos.y;
    }

    pub fn set_size(&mut self, size: Vec2) {
        self.w = size.x.max(MIN_ELEMENT_SIZE);
        self.h = size.y.max(MIN_ELEMENT_SIZE);
    }

    pub fn translate(&mut self, delta: Vec2) {
        self.x += delta.x;
        self.y += delta.y;
    }

    pub fn rotate_by(&mut self, delta: f32) {
        self.rotation = normalize_angle(self.rotation + delta);
    }

    pub fn set_rotation(&mut self, rotation: f32) {
        self.rotation = normalize_angle(rotation);
    }

    pub fn local_to_world(&self, local: Vec2) -> Vec2 {
        let center = self.local_center();
        self.pos() + rotate_around(local, center, self.rotation)
    }

    pub fn world_to_local(&self, world: Vec2) -> Vec2 {
        let center = self.local_center();
        rotate_around(world - self.pos(), center, -self.rotation)
    }

    /// Unrotated bounds in world space.
    pub fn bounds(&self) -> Rect {
        Rect::from_min_size(self.pos(), self.size())
    }

    /// Corners in world space, ordered north-west, north-east, south-east, south-west.
    pub fn corners(&self) -> [Vec2; 4] {
        [
            self.local_to_world(Vec2::ZERO),
            self.local_to_world(Vec2::new(self.w, 0.0)),
            self.local_to_world(Vec2::new(self.w, self.h)),
            self.local_to_world(Vec2::new(0.0, self.h)),
        ]
    }

    pub fn axis_aligned_bounds(&self) -> Rect {
        let corners = self.corners();
        let mut rect = Rect::from_points(corners[0], corners[2]);
        for corner in corners {
            rect = rect.union_point(corner);
        }
        rect
    }

    pub fn hit_test(&self, world: Vec2, tolerance: f32) -> bool {
        let local = self.world_to_local(world);
        let tol = tolerance.max(self.style.stroke_width * 0.5);
        match &self.kind {
            ElementKind::Ellipse => {
                let rx = self.w * 0.5 + tol;
                let ry = self.h * 0.5 + tol;
                let dx = (local.x - self.w * 0.5) / rx;
                let dy = (local.y - self.h * 0.5) / ry;
                dx * dx + dy * dy <= 1.0
            }
            ElementKind::Diamond => {
                let rx = self.w * 0.5 + tol;
                let ry = self.h * 0.5 + tol;
                let dx = (local.x - self.w * 0.5).abs() / rx;
                let dy = (local.y - self.h * 0.5).abs() / ry;
                dx + dy <= 1.0
            }
            ElementKind::Line { points } | ElementKind::Arrow { points } => {
                polyline_hit_test(points, local, tol)
            }
            ElementKind::Freehand { points } => polyline_hit_test(points, local, tol),
            ElementKind::Rectangle
            | ElementKind::Text { .. }
            | ElementKind::Image { .. }
            | ElementKind::Frame { .. }
            | ElementKind::Mermaid { .. } => Rect::from_min_size(Vec2::ZERO, self.size())
                .inflate(tol)
                .contains(local),
        }
    }

    /// Scale point-based geometry when the element's bounding size changes.
    pub fn scale_points(&mut self, old_size: Vec2, new_size: Vec2) {
        let sx = if old_size.x.abs() > f32::EPSILON {
            new_size.x / old_size.x
        } else {
            1.0
        };
        let sy = if old_size.y.abs() > f32::EPSILON {
            new_size.y / old_size.y
        } else {
            1.0
        };
        match &mut self.kind {
            ElementKind::Line { points }
            | ElementKind::Arrow { points }
            | ElementKind::Freehand { points } => {
                for point in points {
                    point.x *= sx;
                    point.y *= sy;
                }
            }
            _ => {}
        }
    }

    pub fn text(&self) -> Option<&str> {
        match &self.kind {
            ElementKind::Text { text } => Some(text),
            _ => None,
        }
    }

    pub fn text_mut(&mut self) -> Option<&mut String> {
        match &mut self.kind {
            ElementKind::Text { text } => Some(text),
            _ => None,
        }
    }

    pub fn frame_name(&self) -> Option<&str> {
        match &self.kind {
            ElementKind::Frame { name } => Some(name),
            _ => None,
        }
    }

    pub fn mermaid_source(&self) -> Option<&str> {
        match &self.kind {
            ElementKind::Mermaid { source } => Some(source),
            _ => None,
        }
    }

    pub fn image_payload(&self) -> Option<(&str, &str, &str)> {
        match &self.kind {
            ElementKind::Image { mime, data, name } => Some((mime, data, name)),
            _ => None,
        }
    }

    pub fn is_fillable(&self) -> bool {
        matches!(
            self.kind,
            ElementKind::Rectangle | ElementKind::Ellipse | ElementKind::Diamond
        )
    }

    pub fn is_linear(&self) -> bool {
        matches!(
            self.kind,
            ElementKind::Line { .. } | ElementKind::Arrow { .. }
        )
    }

    pub fn is_text(&self) -> bool {
        matches!(self.kind, ElementKind::Text { .. })
    }

    pub fn is_frame(&self) -> bool {
        matches!(self.kind, ElementKind::Frame { .. })
    }

    pub fn is_image(&self) -> bool {
        matches!(self.kind, ElementKind::Image { .. })
    }

    pub fn kind_name(&self) -> &'static str {
        self.kind.name()
    }
}

fn polyline_hit_test(points: &[Vec2], local: Vec2, tolerance: f32) -> bool {
    if points.is_empty() {
        return false;
    }
    if points.len() == 1 {
        return points[0].distance(local) <= tolerance;
    }
    points
        .windows(2)
        .any(|segment| distance_point_to_segment(local, segment[0], segment[1]) <= tolerance)
}

fn bounds_of_points(points: &[Vec2]) -> (Vec2, Vec2) {
    if points.is_empty() {
        return (Vec2::ZERO, Vec2::ZERO);
    }
    let mut min = points[0];
    let mut max = points[0];
    for point in &points[1..] {
        min = min.min(*point);
        max = max.max(*point);
    }
    (min, max)
}

pub fn normalize_angle(angle: f32) -> f32 {
    let two_pi = std::f32::consts::TAU;
    let mut value = angle % two_pi;
    if value <= -std::f32::consts::PI {
        value += two_pi;
    } else if value > std::f32::consts::PI {
        value -= two_pi;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style() -> Style {
        Style::default()
    }

    #[test]
    fn local_world_round_trip_with_rotation() {
        let mut element =
            Element::rectangle(Vec2::new(10.0, 20.0), Vec2::new(100.0, 50.0), style());
        element.rotation = 0.7;
        let local = Vec2::new(75.0, 12.0);
        let world = element.local_to_world(local);
        let back = element.world_to_local(world);
        assert!((back.x - local.x).abs() < 1e-3);
        assert!((back.y - local.y).abs() < 1e-3);
    }

    #[test]
    fn hit_tests_each_shape() {
        let rect = Element::rectangle(Vec2::ZERO, Vec2::new(100.0, 50.0), style());
        assert!(rect.hit_test(Vec2::new(50.0, 25.0), 0.0));
        assert!(!rect.hit_test(Vec2::new(150.0, 25.0), 0.0));

        let ellipse = Element::ellipse(Vec2::ZERO, Vec2::new(100.0, 50.0), style());
        assert!(ellipse.hit_test(Vec2::new(50.0, 25.0), 0.0));
        assert!(!ellipse.hit_test(Vec2::new(5.0, 5.0), 0.0));

        let diamond = Element::diamond(Vec2::ZERO, Vec2::new(100.0, 50.0), style());
        assert!(diamond.hit_test(Vec2::new(50.0, 25.0), 0.0));
        assert!(!diamond.hit_test(Vec2::new(5.0, 5.0), 0.0));

        let line = Element::line(&[Vec2::new(0.0, 0.0), Vec2::new(100.0, 100.0)], style());
        assert!(line.hit_test(Vec2::new(50.0, 50.0), 2.0));
        assert!(!line.hit_test(Vec2::new(10.0, 90.0), 2.0));

        let arrow = Element::arrow(&[Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)], style());
        assert!(arrow.hit_test(Vec2::new(50.0, 1.0), 2.0));
    }

    #[test]
    fn point_elements_keep_world_positions_when_created() {
        let points = [
            Vec2::new(10.0, 20.0),
            Vec2::new(30.0, 5.0),
            Vec2::new(50.0, 40.0),
        ];
        let line = Element::line(&points, style());
        assert_eq!(line.pos(), Vec2::new(10.0, 5.0));
        assert_eq!(line.size(), Vec2::new(40.0, 35.0));
        let local: Vec<Vec2> = match &line.kind {
            ElementKind::Line { points } => points.clone(),
            _ => unreachable!(),
        };
        assert_eq!(line.local_to_world(local[0]), points[0]);
        assert_eq!(line.local_to_world(local[2]), points[2]);
    }

    #[test]
    fn scaling_points_tracks_resize() {
        let mut line = Element::line(&[Vec2::new(0.0, 0.0), Vec2::new(100.0, 50.0)], style());
        let old = line.size();
        line.set_size(Vec2::new(200.0, 100.0));
        line.scale_points(old, line.size());
        let points = match &line.kind {
            ElementKind::Line { points } => points,
            _ => unreachable!(),
        };
        assert_eq!(points[1], Vec2::new(200.0, 100.0));
    }

    #[test]
    fn rotated_bounds_are_axis_aligned() {
        let mut element = Element::rectangle(Vec2::new(0.0, 0.0), Vec2::new(100.0, 100.0), style());
        element.rotation = std::f32::consts::FRAC_PI_4;
        let bounds = element.axis_aligned_bounds();
        let diagonal = 100.0 * 2.0_f32.sqrt();
        assert!((bounds.width() - diagonal).abs() < 1e-2);
        assert!((bounds.height() - diagonal).abs() < 1e-2);
    }
}
