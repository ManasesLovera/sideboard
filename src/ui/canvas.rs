use crate::app::SideboardApp;
use crate::ui::{icons, theme};
use egui::{
    Align2, Color32, Context, CornerRadius, CursorIcon, Key, Margin, RichText, Sense, Stroke,
};
use sideboard_core::Camera;
use sideboard_renderer::CanvasTheme;
use sideboard_renderer::convert::{from_egui_vec2, from_pos2};
use sideboard_storage::ThemePreference;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let preference = app.preference();
    let canvas_theme = canvas_theme(preference);
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(canvas_theme.background))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            app.ui.canvas_rect = Some(rect);
            let response = ui.allocate_rect(rect, Sense::click_and_drag());

            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            if response.hovered() && scroll.abs() > 0.01 {
                if let (Some(session), Some(pointer)) = (
                    app.session.as_mut(),
                    ui.input(|input| input.pointer.hover_pos()),
                ) {
                    let center = from_pos2(rect.center());
                    let anchor = from_pos2(pointer);
                    let factor = (scroll * 0.0015).exp().clamp(0.5, 2.0);
                    session
                        .document
                        .camera
                        .zoom_by_factor(anchor, center, factor);
                    app.mark_dirty();
                }
            }

            let space_down = ui.input(|input| input.key_down(Key::Space));
            let middle_down = ui.input(|input| input.pointer.middle_down());
            let pointer_delta = ui.input(|input| input.pointer.delta());
            let dragging = response.dragged() || (middle_down && response.hovered());
            if dragging && pointer_delta != egui::Vec2::ZERO {
                if let Some(session) = app.session.as_mut() {
                    let delta = sideboard_core::Vec2::new(pointer_delta.x, pointer_delta.y);
                    session.document.camera.pan_by_screen(delta);
                    app.mark_dirty();
                }
            }

            if dragging && middle_down {
                ctx.set_cursor_icon(CursorIcon::Grabbing);
            } else if space_down && response.hovered() {
                ctx.set_cursor_icon(CursorIcon::Grab);
            } else if dragging {
                ctx.set_cursor_icon(CursorIcon::Grabbing);
            }

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::ZERO, canvas_theme.background);
            let (show_grid, grid_size) = app
                .repo
                .as_ref()
                .map(|repo| {
                    (
                        repo.workspace().settings.show_grid,
                        repo.workspace().settings.grid_size,
                    )
                })
                .unwrap_or((true, 24.0));
            if let Some(session) = &app.session {
                sideboard_renderer::paint_grid(
                    &painter,
                    &session.document.camera,
                    rect,
                    &canvas_theme,
                    grid_size,
                    show_grid,
                );
                sideboard_renderer::paint_document(
                    &painter,
                    &session.document,
                    &session.document.camera,
                    rect,
                    &canvas_theme,
                    &app.textures,
                );
                if session.document.elements.is_empty() {
                    sideboard_renderer::paint_empty_canvas_hint(&painter, rect, &canvas_theme);
                }
            }

            bottom_bar(ui, app, rect, preference);
        });
}

fn canvas_theme(preference: ThemePreference) -> CanvasTheme {
    if theme::is_dark(preference) {
        CanvasTheme::dark()
    } else {
        CanvasTheme::light()
    }
}

fn bottom_bar(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    rect: egui::Rect,
    preference: ThemePreference,
) {
    let Some(session) = &app.session else {
        return;
    };
    let zoom = session.document.camera.zoom;
    let (show_grid, snap) = app
        .repo
        .as_ref()
        .map(|repo| {
            (
                repo.workspace().settings.show_grid,
                repo.workspace().settings.snap_to_grid,
            )
        })
        .unwrap_or((true, false));

    egui::Area::new(egui::Id::new("canvas-bottom-bar"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -18.0])
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(theme::window_fill(preference))
                .stroke(Stroke::new(1.0_f32, theme::border(preference)))
                .corner_radius(CornerRadius::same(12))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(if theme::is_dark(preference) {
                        90
                    } else {
                        24
                    }),
                })
                .inner_margin(Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if icons::icon_button(ui, icons::Icon::ZoomOut, 30.0, false, true)
                            .on_hover_text("Zoom out")
                            .clicked()
                        {
                            zoom_by(app, rect, 1.0 / 1.2);
                        }
                        ui.menu_button(
                            RichText::new(format!("{:.0}%", zoom * 100.0)).size(11.0),
                            |ui| {
                                if ui.button("50%").clicked() {
                                    zoom_to(app, rect, 0.5);
                                    ui.close_menu();
                                }
                                if ui.button("100%").clicked() {
                                    zoom_to(app, rect, 1.0);
                                    ui.close_menu();
                                }
                                if ui.button("200%").clicked() {
                                    zoom_to(app, rect, 2.0);
                                    ui.close_menu();
                                }
                                if ui.button("Fit to content").clicked() {
                                    fit_content(app, rect);
                                    ui.close_menu();
                                }
                            },
                        );
                        if icons::icon_button(ui, icons::Icon::ZoomIn, 30.0, false, true)
                            .on_hover_text("Zoom in")
                            .clicked()
                        {
                            zoom_by(app, rect, 1.2);
                        }
                        ui.separator();
                        if icons::icon_button(ui, icons::Icon::Fit, 30.0, false, true)
                            .on_hover_text("Fit to content")
                            .clicked()
                        {
                            fit_content(app, rect);
                        }
                        ui.separator();
                        if icons::icon_button(ui, icons::Icon::Grid, 30.0, show_grid, true)
                            .on_hover_text("Toggle grid")
                            .clicked()
                        {
                            app.set_show_grid(!show_grid);
                        }
                        if icons::icon_button(ui, icons::Icon::Snap, 30.0, snap, true)
                            .on_hover_text("Snap to grid")
                            .clicked()
                        {
                            app.set_snap_to_grid(!snap);
                        }
                        if icons::icon_button(ui, icons::Icon::Settings, 30.0, false, true)
                            .on_hover_text("Canvas settings")
                            .clicked()
                        {
                            app.ui.show_settings = true;
                        }
                    });
                });
        });
}

fn zoom_by(app: &mut SideboardApp, rect: egui::Rect, factor: f32) {
    if let Some(session) = &mut app.session {
        let center = from_pos2(rect.center());
        session
            .document
            .camera
            .zoom_by_factor(center, center, factor);
    }
    app.mark_dirty();
}

fn zoom_to(app: &mut SideboardApp, rect: egui::Rect, zoom: f32) {
    if let Some(session) = &mut app.session {
        let center = from_pos2(rect.center());
        session.document.camera.zoom_to(center, center, zoom);
    }
    app.mark_dirty();
}

fn fit_content(app: &mut SideboardApp, rect: egui::Rect) {
    if let Some(session) = &mut app.session {
        match session.document.content_bounds() {
            Some(bounds) => {
                session.document.camera = Camera::fit(bounds, from_egui_vec2(rect.size()), 80.0);
            }
            None => {
                session.document.camera = Camera::new(sideboard_core::Vec2::ZERO, 1.0);
            }
        }
    }
    app.mark_dirty();
}
