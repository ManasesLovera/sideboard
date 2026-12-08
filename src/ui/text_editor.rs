use crate::app::SideboardApp;
use crate::ui::{primary_button, secondary_button, theme};
use egui::{Context, CornerRadius, FontId, Key, Margin, RichText, Stroke};
use sideboard_core::Vec2;
use sideboard_renderer::convert::{from_pos2, to_pos2};

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let Some(state) = app.text_edit.as_ref() else {
        return;
    };
    let id = state.id;
    let mut buffer = state.buffer.clone();
    let request_focus = state.request_focus;

    let Some(session) = &app.session else {
        app.text_edit = None;
        return;
    };
    let Some(element) = session.document.find(id) else {
        app.text_edit = None;
        return;
    };
    if !element.is_text() {
        app.text_edit = None;
        return;
    }
    let camera = session.document.camera;
    let viewport = app.ui.canvas_rect.unwrap_or_else(|| ctx.screen_rect());
    let center = from_pos2(viewport.center());
    let anchor_world = element.local_to_world(Vec2::ZERO);
    let screen = camera.world_to_screen(anchor_world, center);
    let mut position = to_pos2(screen) + egui::vec2(-10.0, -10.0);
    let width = (element.w * camera.zoom).clamp(200.0, 560.0) + 24.0;
    let font_size = (element.style.font_size * camera.zoom).clamp(12.0, 42.0);
    position.x = position.x.clamp(
        viewport.left() + 8.0,
        (viewport.right() - width - 8.0).max(viewport.left() + 8.0),
    );
    position.y = position.y.clamp(
        viewport.top() + 8.0,
        (viewport.bottom() - 120.0).max(viewport.top() + 8.0),
    );
    let preference = app.preference();
    let mut commit = false;
    let mut cancel = false;

    let response = egui::Area::new(egui::Id::new(("sideboard-text-editor", id)))
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::window_fill(preference))
                .stroke(Stroke::new(1.5_f32, theme::accent(preference)))
                .corner_radius(CornerRadius::same(10))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 28,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(60),
                })
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(width);
                    let editor = egui::TextEdit::multiline(&mut buffer)
                        .font(FontId::proportional(font_size))
                        .hint_text("Type something…")
                        .desired_width(width - 4.0)
                        .desired_rows(2)
                        .frame(false);
                    let response = ui.add(editor);
                    if request_focus {
                        response.request_focus();
                    }
                    if ui.input(|input| input.modifiers.command && input.key_pressed(Key::Enter)) {
                        commit = true;
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Esc cancels · Ctrl/Cmd+Enter finishes")
                                .size(9.5)
                                .color(theme::text_muted(preference)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary_button(ui, "Done").clicked() {
                                commit = true;
                            }
                            if secondary_button(ui, "Cancel").clicked() {
                                cancel = true;
                            }
                        });
                    });
                });
        });
    app.ui.text_editor_rect = Some(response.response.rect);
    if request_focus {
        if let Some(state) = app.text_edit.as_mut() {
            state.request_focus = false;
        }
    }

    let buffer_changed = app
        .text_edit
        .as_ref()
        .is_some_and(|state| state.buffer != buffer);
    if buffer_changed {
        if let Some(state) = app.text_edit.as_mut() {
            state.buffer = buffer.clone();
        }
        if let Some(session) = &mut app.session {
            if let Some(element) = session.document.find_mut(id) {
                if let Some(text) = element.text_mut() {
                    *text = buffer.clone();
                }
                let font = element.style.font_size;
                let lines = buffer.lines().count().max(1) as f32;
                element.h = (font * 1.3 * lines).max(font * 1.3);
                session.dirty = true;
            }
        }
        app.autosave.mark_dirty();
    }

    if cancel {
        app.cancel_text_edit();
    } else if commit {
        app.commit_text_edit();
    }
}
