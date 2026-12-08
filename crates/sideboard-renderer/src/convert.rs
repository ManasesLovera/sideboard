use egui::{Color32, Pos2, Rect, Vec2 as EguiVec2};
use sideboard_core::{Rect as CoreRect, Rgba, Vec2};

pub fn to_pos2(point: Vec2) -> Pos2 {
    Pos2::new(point.x, point.y)
}

pub fn to_egui_vec2(vector: Vec2) -> EguiVec2 {
    EguiVec2::new(vector.x, vector.y)
}

pub fn from_pos2(point: Pos2) -> Vec2 {
    Vec2::new(point.x, point.y)
}

pub fn from_egui_vec2(vector: EguiVec2) -> Vec2 {
    Vec2::new(vector.x, vector.y)
}

pub fn to_color32(color: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

pub fn to_egui_rect(rect: CoreRect) -> Rect {
    Rect::from_min_max(to_pos2(rect.min), to_pos2(rect.max))
}

pub fn with_opacity(color: Color32, opacity: f32) -> Color32 {
    color.gamma_multiply(opacity.clamp(0.0, 1.0))
}
