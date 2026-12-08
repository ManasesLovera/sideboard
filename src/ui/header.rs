use crate::app::SideboardApp;
use crate::ui::dialogs::Dialog;
use crate::ui::{icons, primary_button, secondary_button, theme};
use egui::{Align, Context, Layout, Margin, RichText, Stroke};

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let preference = app.preference();
    let background = theme::window_fill(preference);
    let border = theme::border(preference);
    let muted = theme::text_muted(preference);
    let dashboard = app.show_dashboard || app.session.is_none();
    let session = app.session.as_ref().map(|session| {
        (
            session.document.id,
            session.document.name.clone(),
            session.scope_id,
            session.dirty,
        )
    });
    let scope_name = session
        .as_ref()
        .map(|(_, _, scope_id, _)| app.scope_name(*scope_id))
        .unwrap_or_default();

    egui::TopBottomPanel::top("sideboard-header")
        .exact_height(62.0)
        .frame(
            egui::Frame::NONE
                .fill(background)
                .stroke(Stroke::new(1.0_f32, border))
                .inner_margin(Margin {
                    left: 20,
                    right: 16,
                    top: 0,
                    bottom: 0,
                }),
        )
        .show(ctx, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.set_height(62.0);
                if dashboard || session.is_none() {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new("Overview").size(18.0).strong());
                        ui.label(RichText::new("Local workspace").size(11.0).color(muted));
                    });
                } else if let Some((board_id, title, _, _)) = &session {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(RichText::new(&scope_name).size(10.5).color(muted));
                            ui.label(RichText::new("/").size(10.5).color(muted));
                            ui.label(RichText::new("whiteboard").size(10.5).color(muted));
                        });
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(RichText::new(title).size(17.0).strong());
                            if icons::icon_button(ui, icons::Icon::Edit, 24.0, false, true)
                                .on_hover_text("Rename whiteboard")
                                .clicked()
                            {
                                app.ui.dialog = Dialog::RenameBoard {
                                    id: *board_id,
                                    name: title.clone(),
                                };
                            }
                        });
                    });
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, icons::Icon::Settings, 32.0, false, true)
                        .on_hover_text("Settings")
                        .clicked()
                    {
                        app.ui.show_settings = true;
                    }
                    let theme_icon = if app.dark() {
                        icons::Icon::Sun
                    } else {
                        icons::Icon::Moon
                    };
                    if icons::icon_button(ui, theme_icon, 32.0, false, true)
                        .on_hover_text(if app.dark() {
                            "Switch to light theme"
                        } else {
                            "Switch to dark theme"
                        })
                        .clicked()
                    {
                        app.toggle_theme();
                    }

                    if dashboard || session.is_none() {
                        if primary_button(ui, "New whiteboard").clicked() {
                            if let Some(scope_id) = app.default_scope_id() {
                                app.ui.dialog = Dialog::NewBoard {
                                    scope_id,
                                    name: "Untitled".to_owned(),
                                };
                            }
                        }
                    } else if let Some((board_id, _, scope_id, dirty)) = &session {
                        ui.add_space(4.0_f32);
                        if *dirty {
                            if secondary_button(ui, "Save").clicked() {
                                app.save_now();
                            }
                            ui.label(RichText::new("Unsaved").size(10.5).color(muted));
                        } else {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(14.0, 14.0),
                                    egui::Sense::hover(),
                                );
                                icons::paint_icon(
                                    ui.painter(),
                                    rect,
                                    icons::Icon::Check,
                                    theme::accent(preference).gamma_multiply(0.8),
                                );
                                ui.label(RichText::new("Saved").size(10.5).color(muted));
                            });
                        }
                        if icons::icon_button(ui, icons::Icon::Plus, 32.0, false, true)
                            .on_hover_text("New whiteboard in this scope")
                            .clicked()
                        {
                            app.ui.dialog = Dialog::NewBoard {
                                scope_id: *scope_id,
                                name: "Untitled".to_owned(),
                            };
                        }
                        ui.menu_button(RichText::new("Export").size(12.0), |ui| {
                            if ui.button("Export JSON…").clicked() {
                                app.export_json();
                                ui.close_menu();
                            }
                            if ui.button("Export PNG…").clicked() {
                                app.export_png();
                                ui.close_menu();
                            }
                            if ui.button("Export SVG…").clicked() {
                                app.export_svg();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Import JSON…").clicked() {
                                app.import_json(ui.ctx());
                                ui.close_menu();
                            }
                            if ui.button("Insert image…").clicked() {
                                app.insert_image_dialog(ui.ctx());
                                ui.close_menu();
                            }
                            ui.separator();
                            ui.add_enabled(false, egui::Button::new("Export frame…"))
                                .on_disabled_hover_text("Planned for a later iteration");
                        });
                        let _ = board_id;
                    }
                });
            });
        });
}
