pub mod canvas;
pub mod dashboard;
pub mod dialogs;
pub mod header;
pub mod icons;
pub mod main;
pub mod sidebar;
pub mod startup;
pub mod theme;
pub mod toast;
pub mod toolbar;
pub mod windows;

use egui::{Color32, CornerRadius, Margin, Response, RichText, Stroke, Ui};

pub fn primary_button(ui: &mut Ui, text: impl Into<String>) -> Response {
    let dark = ui.visuals().dark_mode;
    let text_color = if dark {
        Color32::from_rgb(0x10, 0x14, 0x1c)
    } else {
        Color32::WHITE
    };
    let accent = ui.visuals().selection.stroke.color;
    ui.add(
        egui::Button::new(RichText::new(text.into()).size(13.0).color(text_color))
            .fill(accent)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 32.0)),
    )
}

pub fn secondary_button(ui: &mut Ui, text: impl Into<String>) -> Response {
    let visuals = ui.visuals().clone();
    ui.add(
        egui::Button::new(RichText::new(text.into()).size(13.0))
            .fill(visuals.widgets.inactive.weak_bg_fill)
            .stroke(Stroke::new(
                1.0_f32,
                visuals.widgets.inactive.bg_stroke.color,
            ))
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 32.0)),
    )
}

pub fn danger_button(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text.into()).size(13.0).color(Color32::WHITE))
            .fill(Color32::from_rgb(0xdc, 0x26, 0x26))
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(8))
            .min_size(egui::vec2(0.0, 32.0)),
    )
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .size(10.5)
            .color(theme::text_muted_from_ui(ui))
            .strong(),
    );
}

pub fn muted(ui: &mut Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text.into())
            .size(11.5)
            .color(theme::text_muted_from_ui(ui)),
    );
}

pub fn badge(ui: &mut Ui, text: impl Into<String>, fill: Color32, color: Color32) {
    egui::Frame::NONE
        .fill(fill)
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text.into()).size(10.0).color(color));
        });
}

pub fn card_frame(ui: &Ui) -> egui::Frame {
    egui::Frame::NONE
        .fill(ui.visuals().faint_bg_color)
        .stroke(Stroke::new(1.0_f32, theme::border_from_ui(ui)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
}

pub fn close_button(ui: &mut Ui) -> bool {
    icons::icon_button(ui, icons::Icon::Close, 26.0, false, true)
        .on_hover_text("Close")
        .clicked()
}
