use crate::app::{SideboardApp, ToastKind};
use crate::ui::{icons, theme};
use egui::{Align2, Color32, Context, Layout, RichText};
use std::time::Duration;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let Some(toast) = app.ui.toast.as_ref() else {
        return;
    };
    let lifetime = match toast.kind {
        ToastKind::Error => Duration::from_secs(9),
        _ => Duration::from_secs(4),
    };
    if toast.created.elapsed() >= lifetime {
        app.ui.toast = None;
        return;
    }
    let kind = toast.kind;
    let message = toast.message.clone();
    let preference = app.preference();
    let (fill, text_color, icon) = match kind {
        ToastKind::Error => (
            Color32::from_rgb(0x7f, 0x1d, 0x1d),
            Color32::WHITE,
            icons::Icon::Info,
        ),
        ToastKind::Success => (
            Color32::from_rgb(0x16, 0x65, 0x34),
            Color32::WHITE,
            icons::Icon::Check,
        ),
        ToastKind::Info => (
            theme::window_fill(preference),
            theme::text_primary(preference),
            icons::Icon::Info,
        ),
    };
    let mut close = false;
    egui::Area::new(egui::Id::new("sideboard-toast"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -84.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(fill)
                .stroke(egui::Stroke::new(1.0_f32, text_color.gamma_multiply(0.15)))
                .corner_radius(egui::CornerRadius::same(10))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(60),
                })
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_max_width(440.0);
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                        icons::paint_icon(ui.painter(), rect, icon, text_color);
                        ui.label(RichText::new(message).size(12.0).color(text_color));
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            let (rect, response) = ui
                                .allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                            icons::paint_icon(
                                ui.painter(),
                                rect,
                                icons::Icon::Close,
                                text_color.gamma_multiply(0.7),
                            );
                            if response.clicked() {
                                close = true;
                            }
                        });
                    });
                });
        });
    if close {
        app.ui.toast = None;
    }
    ctx.request_repaint_after(Duration::from_millis(200));
}
