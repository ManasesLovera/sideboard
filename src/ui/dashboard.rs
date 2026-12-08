use crate::app::SideboardApp;
use crate::ui::dialogs::Dialog;
use crate::ui::{icons, primary_button, secondary_button, section_label, theme};
use egui::{
    Align, Color32, Context, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke,
};
use sideboard_storage::BoardMeta;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let preference = app.preference();
    let (workspace_name, scope_count, board_count, element_count, recent) = {
        let Some(repo) = &app.repo else {
            return;
        };
        let workspace = repo.workspace();
        let recent = workspace
            .recent_boards(8)
            .into_iter()
            .map(|board| {
                let scope = workspace
                    .scope_of_board(board.id)
                    .and_then(|id| workspace.scope(id))
                    .map(|scope| scope.name.clone())
                    .unwrap_or_else(|| "Scope".to_owned());
                (board, scope)
            })
            .collect::<Vec<_>>();
        (
            workspace.name.clone(),
            workspace.scopes.len(),
            workspace.board_count(),
            workspace
                .all_boards()
                .map(|board| board.element_count)
                .sum::<usize>(),
            recent,
        )
    };
    let mut open_board = None;

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme::panel_fill(preference)))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let width = ui.available_width().min(1080.0);
                    let left = ((ui.available_width() - width) * 0.5).max(0.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space(left);
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            ui.add_space(34.0_f32);
                            ui.label(RichText::new("Your workspace").size(28.0).strong());
                            ui.add_space(4.0_f32);
                            ui.label(
                                RichText::new(format!(
                                    "{} · {board_count} whiteboards · everything stays on this machine",
                                    workspace_name
                                ))
                                .size(12.5)
                                .color(theme::text_muted(preference)),
                            );
                            ui.add_space(18.0_f32);
                            ui.horizontal(|ui| {
                                if primary_button(ui, "New whiteboard").clicked() {
                                    if let Some(scope_id) = app.default_scope_id() {
                                        app.ui.dialog = Dialog::NewBoard {
                                            scope_id,
                                            name: "Untitled".to_owned(),
                                        };
                                    }
                                }
                                if secondary_button(ui, "New scope").clicked() {
                                    app.ui.dialog = Dialog::NewScope {
                                        name: "New scope".to_owned(),
                                    };
                                }
                            });
                            ui.add_space(24.0_f32);

                            ui.columns(3, |columns| {
                                stat_card(
                                    &mut columns[0],
                                    preference,
                                    icons::Icon::Folder,
                                    &scope_count.to_string(),
                                    "Scopes",
                                );
                                stat_card(
                                    &mut columns[1],
                                    preference,
                                    icons::Icon::Board,
                                    &board_count.to_string(),
                                    "Whiteboards",
                                );
                                stat_card(
                                    &mut columns[2],
                                    preference,
                                    icons::Icon::Layers,
                                    &element_count.to_string(),
                                    "Elements",
                                );
                            });

                            ui.add_space(30.0_f32);
                            section_label(ui, "Recent whiteboards");
                            ui.add_space(8.0_f32);
                            if recent.is_empty() {
                                empty_state(ui, preference, app);
                            } else {
                                for chunk in recent.chunks(2) {
                                    ui.columns(2, |columns| {
                                        for (index, (board, scope)) in chunk.iter().enumerate() {
                                            if recent_card(
                                                &mut columns[index],
                                                preference,
                                                board,
                                                scope,
                                            ) {
                                                open_board = Some(board.id);
                                            }
                                        }
                                    });
                                    ui.add_space(10.0_f32);
                                }
                            }

                            ui.add_space(24.0_f32);
                            tips_card(ui, preference);
                            ui.add_space(40.0_f32);
                        });
                    });
                });
        });

    if let Some(id) = open_board {
        app.open_board(ctx, id);
    }
}

fn stat_card(
    ui: &mut egui::Ui,
    preference: sideboard_storage::ThemePreference,
    icon: icons::Icon,
    value: &str,
    label: &str,
) {
    egui::Frame::NONE
        .fill(theme::window_fill(preference))
        .stroke(Stroke::new(1.0_f32, theme::border(preference)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
            icons::paint_icon(
                ui.painter(),
                rect,
                icon,
                theme::accent(preference).gamma_multiply(0.9),
            );
            ui.add_space(4.0_f32);
            ui.label(RichText::new(value).size(22.0).strong());
            ui.label(
                RichText::new(label)
                    .size(11.0)
                    .color(theme::text_muted(preference)),
            );
        });
}

fn recent_card(
    ui: &mut egui::Ui,
    preference: sideboard_storage::ThemePreference,
    board: &BoardMeta,
    scope: &str,
) -> bool {
    let desired = egui::vec2(ui.available_width(), 96.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().with_clip_rect(rect);
    let fill = if hovered {
        ui.visuals().faint_bg_color
    } else {
        theme::window_fill(preference)
    };
    painter.rect_filled(rect, CornerRadius::same(12), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(
            1.0_f32,
            if hovered {
                theme::accent(preference).gamma_multiply(0.7)
            } else {
                theme::border(preference)
            },
        ),
        egui::StrokeKind::Middle,
    );

    let icon_rect = Rect::from_min_size(rect.min + egui::vec2(14.0, 14.0), egui::vec2(20.0, 20.0));
    icons::paint_icon(
        &painter,
        icon_rect,
        icons::Icon::Board,
        theme::accent(preference),
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.top() + 16.0),
        egui::Align2::LEFT_TOP,
        &board.name,
        FontId::proportional(14.0),
        theme::text_primary(preference),
    );
    painter.text(
        Pos2::new(rect.left() + 44.0, rect.top() + 38.0),
        egui::Align2::LEFT_TOP,
        scope,
        FontId::proportional(11.0),
        theme::text_muted(preference),
    );
    painter.text(
        Pos2::new(rect.left() + 14.0, rect.bottom() - 24.0),
        egui::Align2::LEFT_TOP,
        format!(
            "{} · {} elements",
            SideboardApp::relative_time(board.updated_at),
            board.element_count
        ),
        FontId::proportional(10.5),
        theme::text_muted(preference),
    );

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn empty_state(
    ui: &mut egui::Ui,
    preference: sideboard_storage::ThemePreference,
    app: &mut SideboardApp,
) {
    egui::Frame::NONE
        .fill(theme::window_fill(preference))
        .stroke(Stroke::new(1.0_f32, theme::border(preference)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(28)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), Sense::hover());
                icons::paint_icon(
                    ui.painter(),
                    rect,
                    icons::Icon::Sparkle,
                    theme::accent(preference),
                );
                ui.add_space(8.0_f32);
                ui.label(RichText::new("No whiteboards yet").size(16.0).strong());
                ui.add_space(3.0_f32);
                ui.label(
                    RichText::new("Create your first whiteboard and start drawing.")
                        .size(12.0)
                        .color(theme::text_muted(preference)),
                );
                ui.add_space(12.0_f32);
                if primary_button(ui, "Create whiteboard").clicked() {
                    if let Some(scope_id) = app.default_scope_id() {
                        app.ui.dialog = Dialog::NewBoard {
                            scope_id,
                            name: "Untitled".to_owned(),
                        };
                    }
                }
            });
        });
}

fn tips_card(ui: &mut egui::Ui, preference: sideboard_storage::ThemePreference) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(
            theme::accent(preference).r(),
            theme::accent(preference).g(),
            theme::accent(preference).b(),
            18,
        ))
        .stroke(Stroke::new(
            1.0_f32,
            theme::accent(preference).gamma_multiply(0.25),
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                icons::paint_icon(
                    ui.painter(),
                    rect,
                    icons::Icon::Sparkle,
                    theme::accent(preference),
                );
                ui.add_space(4.0_f32);
                ui.label(
                    RichText::new("Tip")
                        .size(11.5)
                        .strong()
                        .color(theme::text_primary(preference)),
                );
                ui.label(
                    RichText::new("Space + drag to pan · mouse wheel to zoom · Ctrl+S saves")
                        .size(11.5)
                        .color(theme::text_muted(preference)),
                );
            });
        });
}
