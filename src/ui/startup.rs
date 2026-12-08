use crate::app::SideboardApp;
use crate::ui::theme;
use crate::ui::{icons, primary_button, secondary_button};
use egui::{Align2, Context, Layout, RichText};

pub fn show(ctx: &Context, app: &mut SideboardApp, error: &str) {
    let preference = app.preference();
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme::panel_fill(preference)))
        .show(ctx, |ui| {
            ui.add_space((ui.available_height() * 0.5 - 220.0).max(24.0));
            ui.vertical_centered(|ui| {
                egui::Frame::NONE
                    .fill(theme::window_fill(preference))
                    .stroke(egui::Stroke::new(1.0_f32, theme::border(preference)))
                    .corner_radius(egui::CornerRadius::same(16))
                    .inner_margin(28)
                    .show(ui, |ui| {
                        ui.set_width(540.0);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(46.0, 46.0),
                            egui::Sense::hover(),
                        );
                        icons::paint_logo(
                            ui.painter(),
                            rect,
                            theme::accent(preference),
                            egui::Color32::WHITE,
                        );
                        ui.add_space(14_f32);
                        ui.label(RichText::new("Sideboard could not open").size(22.0).strong());
                        ui.add_space(6_f32);
                        ui.label(
                            RichText::new(
                                "The local workspace could not be read. Your data has not been overwritten.",
                            )
                            .size(12.5)
                            .color(theme::text_muted(preference)),
                        );
                        ui.add_space(14_f32);
                        egui::Frame::NONE
                            .fill(ui.visuals().faint_bg_color)
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(10)
                            .show(ui, |ui| {
                                ui.label(RichText::new(error).size(11.5).monospace());
                            });
                        ui.add_space(10_f32);
                        ui.label(
                            RichText::new(format!(
                                "Data folder: {}",
                                sideboard_storage::default_data_dir().display()
                            ))
                            .size(10.5)
                            .color(theme::text_muted(preference)),
                        );
                        ui.add_space(18_f32);
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary_button(ui, "Retry").clicked() {
                                app.retry_startup(ctx);
                            }
                            if secondary_button(ui, "Quit").clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        });
                    });
            });
        });
}
