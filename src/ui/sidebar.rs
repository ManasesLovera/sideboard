use crate::app::SideboardApp;
use crate::ui::dialogs::Dialog;
use crate::ui::{icons, section_label, theme};
use egui::{
    Align, Context, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke, TextEdit,
};
use sideboard_storage::{BoardMeta, Scope, ThemePreference};
use uuid::Uuid;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let Some(repo) = &app.repo else {
        return;
    };
    let preference = repo.workspace().settings.theme;
    let collapsed = repo.workspace().settings.sidebar_collapsed;
    let width = repo.workspace().settings.sidebar_width;
    if collapsed {
        show_rail(ctx, app, preference);
    } else {
        show_expanded(ctx, app, preference, width);
    }
}

fn panel_frame(preference: ThemePreference) -> egui::Frame {
    egui::Frame::NONE
        .fill(theme::panel_fill(preference))
        .stroke(Stroke::new(1.0_f32, theme::border(preference)))
        .inner_margin(Margin {
            left: 12,
            right: 12,
            top: 12,
            bottom: 10,
        })
}

fn show_rail(ctx: &Context, app: &mut SideboardApp, preference: ThemePreference) {
    egui::SidePanel::left("sideboard-rail")
        .exact_width(58.0)
        .resizable(false)
        .frame(panel_frame(preference))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
                icons::paint_logo(
                    ui.painter(),
                    rect,
                    theme::accent(preference),
                    egui::Color32::WHITE,
                );
                if response.clicked() {
                    app.show_dashboard = true;
                }
                response.on_hover_text("Overview");
                ui.add_space(8.0_f32);
                if icons::icon_button(ui, icons::Icon::ChevronRight, 34.0, false, true)
                    .on_hover_text("Expand sidebar")
                    .clicked()
                {
                    app.set_sidebar_collapsed(false);
                }
                ui.add_space(14.0_f32);
                if icons::icon_button(ui, icons::Icon::Home, 36.0, app.show_dashboard, true)
                    .on_hover_text("Overview")
                    .clicked()
                {
                    app.show_dashboard = true;
                }
                if icons::icon_button(ui, icons::Icon::Plus, 36.0, false, true)
                    .on_hover_text("New whiteboard")
                    .clicked()
                {
                    if let Some(scope_id) = app.default_scope_id() {
                        app.ui.dialog = Dialog::NewBoard {
                            scope_id,
                            name: "Untitled".to_owned(),
                        };
                    }
                }

                ui.add_space((ui.available_height() - 170.0).max(12.0));
                if icons::icon_button(ui, icons::Icon::Settings, 36.0, false, true)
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
                if icons::icon_button(ui, theme_icon, 36.0, false, true)
                    .on_hover_text("Toggle theme")
                    .clicked()
                {
                    app.toggle_theme();
                }
                if icons::icon_button(ui, icons::Icon::Info, 36.0, false, true)
                    .on_hover_text("About Sideboard")
                    .clicked()
                {
                    app.ui.show_about = true;
                }
                ui.add_space(6.0_f32);
            });
        });
}

fn show_expanded(ctx: &Context, app: &mut SideboardApp, preference: ThemePreference, width: f32) {
    let (workspace_name, board_count) = {
        let Some(repo) = &app.repo else {
            return;
        };
        (
            repo.workspace().name.clone(),
            repo.workspace().board_count(),
        )
    };
    let (scopes, selected_scope, selected_board, query) = {
        let Some(repo) = &app.repo else {
            return;
        };
        (
            repo.workspace().scopes.clone(),
            repo.workspace().selected_scope,
            app.session.as_ref().map(|session| session.document.id),
            app.ui.search.trim().to_lowercase(),
        )
    };
    let mut open_board = None;

    let response = egui::SidePanel::left("sideboard-sidebar")
        .resizable(true)
        .default_width(width)
        .width_range(236.0..=410.0)
        .frame(panel_frame(preference))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
                icons::paint_logo(
                    ui.painter(),
                    rect,
                    theme::accent(preference),
                    egui::Color32::WHITE,
                );
                if response.clicked() {
                    app.show_dashboard = true;
                }
                ui.add_space(2.0_f32);
                ui.label(RichText::new("Sideboard").size(16.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, icons::Icon::ChevronLeft, 26.0, false, true)
                        .on_hover_text("Collapse sidebar")
                        .clicked()
                    {
                        app.set_sidebar_collapsed(true);
                    }
                });
            });
            ui.add_space(12.0_f32);

            workspace_card(ui, app, preference, &workspace_name, board_count);
            ui.add_space(8.0_f32);
            if nav_row(
                ui,
                preference,
                icons::Icon::Home,
                "Overview",
                app.show_dashboard,
            ) {
                app.show_dashboard = true;
            }
            ui.add_space(6.0_f32);
            search_field(ui, app, preference);
            ui.add_space(14.0_f32);

            ui.horizontal(|ui| {
                section_label(ui, "Scopes");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, icons::Icon::Plus, 24.0, false, true)
                        .on_hover_text("New scope")
                        .clicked()
                    {
                        app.ui.dialog = Dialog::NewScope {
                            name: "New scope".to_owned(),
                        };
                    }
                });
            });
            ui.add_space(4.0_f32);

            let remaining = (ui.available_height() - 46.0).max(120.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(remaining)
                .show(ui, |ui| {
                    if !query.is_empty() {
                        let mut matches = Vec::new();
                        for scope in &scopes {
                            for board in &scope.boards {
                                if board.name.to_lowercase().contains(&query)
                                    || scope.name.to_lowercase().contains(&query)
                                {
                                    matches.push((board.clone(), scope.name.clone()));
                                }
                            }
                        }
                        ui.label(
                            RichText::new(format!("{} results", matches.len()))
                                .size(11.0)
                                .color(theme::text_muted(preference)),
                        );
                        ui.add_space(4.0_f32);
                        if matches.is_empty() {
                            ui.label(
                                RichText::new("No whiteboards match this search.")
                                    .size(11.5)
                                    .color(theme::text_muted(preference)),
                            );
                        }
                        for (board, scope_name) in matches {
                            board_row(
                                ui,
                                app,
                                preference,
                                &board,
                                Some(&scope_name),
                                selected_board == Some(board.id),
                                &mut open_board,
                            );
                        }
                    } else {
                        for scope in &scopes {
                            scope_rows(
                                ui,
                                app,
                                preference,
                                scope,
                                selected_scope == Some(scope.id),
                                selected_board,
                                &mut open_board,
                            );
                        }
                        ui.add_space(8.0_f32);
                    }
                });

            ui.add_space(6.0_f32);
            ui.separator();
            ui.horizontal(|ui| {
                if icons::icon_button(ui, icons::Icon::Settings, 28.0, false, true)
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
                if icons::icon_button(ui, theme_icon, 28.0, false, true)
                    .on_hover_text("Toggle theme")
                    .clicked()
                {
                    app.toggle_theme();
                }
                if icons::icon_button(ui, icons::Icon::Info, 28.0, false, true)
                    .on_hover_text("About Sideboard")
                    .clicked()
                {
                    app.ui.show_about = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("v0.1.0")
                            .size(10.0)
                            .color(theme::text_muted(preference)),
                    );
                });
            });
        });
    let new_width = response.response.rect.width();
    if (new_width - width).abs() > 0.5 {
        if let Some(repo) = &mut app.repo {
            repo.workspace_mut().settings.sidebar_width = new_width;
        }
    }
    if let Some(id) = open_board {
        app.open_board(ctx, id);
    }
}

fn workspace_card(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    preference: ThemePreference,
    name: &str,
    board_count: usize,
) {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 58.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(
        rect,
        CornerRadius::same(10),
        if hovered {
            ui.visuals().widgets.hovered.weak_bg_fill
        } else {
            ui.visuals().faint_bg_color
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, theme::border(preference)),
        egui::StrokeKind::Middle,
    );
    painter.text(
        rect.left_top() + egui::vec2(11.0, 9.0),
        egui::Align2::LEFT_TOP,
        name,
        FontId::proportional(13.0),
        theme::text_primary(preference),
    );
    painter.text(
        rect.left_top() + egui::vec2(11.0, 30.0),
        egui::Align2::LEFT_TOP,
        format!("Local workspace · {board_count} whiteboards"),
        FontId::proportional(10.0),
        theme::text_muted(preference),
    );
    icons::paint_icon(
        &painter,
        egui::Rect::from_center_size(
            egui::Pos2::new(rect.right() - 18.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        ),
        icons::Icon::ChevronDown,
        theme::text_muted(preference),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        app.ui.show_settings = true;
    }
}

fn nav_row(
    ui: &mut egui::Ui,
    preference: ThemePreference,
    icon: icons::Icon,
    label: &str,
    active: bool,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
    let painter = ui.painter().with_clip_rect(rect);
    if active {
        painter.rect_filled(
            rect,
            CornerRadius::same(8),
            theme::accent_alpha(preference, 30),
        );
    } else if response.hovered() {
        painter.rect_filled(
            rect,
            CornerRadius::same(8),
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }
    let color = if active {
        theme::accent(preference)
    } else {
        theme::text_primary(preference)
    };
    icons::paint_icon(
        &painter,
        egui::Rect::from_center_size(
            egui::Pos2::new(rect.left() + 18.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        icon,
        color,
    );
    painter.text(
        egui::Pos2::new(rect.left() + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.0),
        color,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn search_field(ui: &mut egui::Ui, app: &mut SideboardApp, preference: ThemePreference) {
    egui::Frame::NONE
        .fill(ui.visuals().faint_bg_color)
        .stroke(Stroke::new(1.0_f32, theme::border(preference)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
                icons::paint_icon(
                    ui.painter(),
                    rect,
                    icons::Icon::Search,
                    theme::text_muted(preference),
                );
                let width = ui.available_width();
                let response = ui.add(
                    TextEdit::singleline(&mut app.ui.search)
                        .frame(false)
                        .hint_text("Search whiteboards…")
                        .desired_width(width),
                );
                if response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                    app.ui.search.clear();
                    response.surrender_focus();
                }
            });
        });
}

fn scope_rows(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    preference: ThemePreference,
    scope: &Scope,
    selected: bool,
    selected_board: Option<Uuid>,
    open_board: &mut Option<Uuid>,
) {
    ui.horizontal(|ui| {
        let chevron = if scope.collapsed {
            icons::Icon::ChevronRight
        } else {
            icons::Icon::ChevronDown
        };
        if icons::icon_button(ui, chevron, 22.0, false, true).clicked() {
            app.toggle_scope_collapsed(scope.id);
        }
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
        icons::paint_icon(
            ui.painter(),
            rect,
            icons::Icon::Folder,
            if selected {
                theme::accent(preference)
            } else {
                theme::text_muted(preference)
            },
        );
        let title = ui.selectable_label(selected, RichText::new(&scope.name).size(12.5));
        if title.clicked() {
            app.select_scope(scope.id);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            more_menu(ui, |ui| {
                if ui.button("New whiteboard").clicked() {
                    app.ui.dialog = Dialog::NewBoard {
                        scope_id: scope.id,
                        name: "Untitled".to_owned(),
                    };
                    ui.close_menu();
                }
                if ui.button("Rename scope").clicked() {
                    app.ui.dialog = Dialog::RenameScope {
                        id: scope.id,
                        name: scope.name.clone(),
                    };
                    ui.close_menu();
                }
                if ui.button("Move up").clicked() {
                    app.move_scope(scope.id, -1);
                    ui.close_menu();
                }
                if ui.button("Move down").clicked() {
                    app.move_scope(scope.id, 1);
                    ui.close_menu();
                }
                ui.separator();
                if ui
                    .button(RichText::new("Delete scope").color(ui.visuals().error_fg_color))
                    .clicked()
                {
                    app.ui.dialog = Dialog::DeleteScope {
                        id: scope.id,
                        name: scope.name.clone(),
                        board_count: scope.boards.len(),
                    };
                    ui.close_menu();
                }
            });
            ui.label(
                RichText::new(scope.boards.len().to_string())
                    .size(10.0)
                    .color(theme::text_muted(preference)),
            );
        });
    });

    if !scope.collapsed {
        if scope.boards.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(28.0_f32);
                ui.label(
                    RichText::new("No whiteboards")
                        .size(10.5)
                        .color(theme::text_muted(preference)),
                );
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("+ New")
                                .size(10.5)
                                .color(theme::accent(preference)),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    app.ui.dialog = Dialog::NewBoard {
                        scope_id: scope.id,
                        name: "Untitled".to_owned(),
                    };
                }
            });
        }
        for board in &scope.boards {
            board_row(
                ui,
                app,
                preference,
                board,
                None,
                selected_board == Some(board.id),
                open_board,
            );
        }
        ui.add_space(4.0_f32);
    }
}

fn board_row(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    preference: ThemePreference,
    board: &BoardMeta,
    scope_label: Option<&str>,
    selected: bool,
    open_board: &mut Option<Uuid>,
) {
    ui.horizontal(|ui| {
        ui.add_space(24.0_f32);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
        icons::paint_icon(
            ui.painter(),
            rect,
            icons::Icon::Board,
            if selected {
                theme::accent(preference)
            } else {
                theme::text_muted(preference)
            },
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let title = ui.selectable_label(selected, RichText::new(&board.name).size(12.0));
            if title.clicked() {
                *open_board = Some(board.id);
            }
            let detail = if let Some(scope) = scope_label {
                format!(
                    "{} · {}",
                    scope,
                    SideboardApp::relative_time(board.updated_at)
                )
            } else {
                format!(
                    "{} · {} elements",
                    SideboardApp::relative_time(board.updated_at),
                    board.element_count
                )
            };
            ui.label(
                RichText::new(detail)
                    .size(9.5)
                    .color(theme::text_muted(preference)),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            more_menu(ui, |ui| {
                if ui.button("Rename").clicked() {
                    app.ui.dialog = Dialog::RenameBoard {
                        id: board.id,
                        name: board.name.clone(),
                    };
                    ui.close_menu();
                }
                if ui.button("Duplicate").clicked() {
                    app.duplicate_board(ui.ctx(), board.id);
                    ui.close_menu();
                }
                if ui.button("Move to…").clicked() {
                    let target = app
                        .repo
                        .as_ref()
                        .and_then(|repo| {
                            let workspace = repo.workspace();
                            let current = workspace.scope_of_board(board.id);
                            workspace
                                .scopes
                                .iter()
                                .find(|scope| Some(scope.id) != current)
                                .or_else(|| workspace.scopes.first())
                                .map(|scope| scope.id)
                        })
                        .unwrap_or(board.id);
                    app.ui.dialog = Dialog::MoveBoard {
                        id: board.id,
                        name: board.name.clone(),
                        target_scope: target,
                    };
                    ui.close_menu();
                }
                ui.separator();
                if ui
                    .button(RichText::new("Delete").color(ui.visuals().error_fg_color))
                    .clicked()
                {
                    app.ui.dialog = Dialog::DeleteBoard {
                        id: board.id,
                        name: board.name.clone(),
                    };
                    ui.close_menu();
                }
            });
        });
    });
}

fn more_menu(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(4.0, 2.0);
        egui::menu::menu_custom_button(
            ui,
            egui::Button::new(RichText::new("⋯").size(16.0)).frame(false),
            add_contents,
        );
    });
}
