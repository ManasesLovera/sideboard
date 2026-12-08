use crate::app::SideboardApp;
use crate::ui::{danger_button, icons, primary_button, secondary_button};
use egui::{Align, Align2, Context, Key, Layout, RichText, TextEdit, Ui};
use uuid::Uuid;

#[derive(Default)]
pub enum Dialog {
    #[default]
    None,
    NewScope {
        name: String,
    },
    RenameScope {
        id: Uuid,
        name: String,
    },
    NewBoard {
        scope_id: Uuid,
        name: String,
    },
    RenameBoard {
        id: Uuid,
        name: String,
    },
    DeleteBoard {
        id: Uuid,
        name: String,
    },
    DeleteScope {
        id: Uuid,
        name: String,
        board_count: usize,
    },
    MoveBoard {
        id: Uuid,
        name: String,
        target_scope: Uuid,
    },
    Message {
        title: String,
        message: String,
    },
}

impl Dialog {
    pub fn is_open(&self) -> bool {
        !matches!(self, Dialog::None)
    }
}

enum Action {
    None,
    Close,
    CreateScope(String),
    RenameScope(Uuid, String),
    CreateBoard(Uuid, String),
    RenameBoard(Uuid, String),
    DeleteBoard(Uuid),
    DeleteScope(Uuid),
    MoveBoard(Uuid, Uuid),
}

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let mut dialog = std::mem::take(&mut app.ui.dialog);
    if matches!(dialog, Dialog::None) {
        return;
    }
    let mut action = Action::None;

    match &mut dialog {
        Dialog::None => {}
        Dialog::NewScope { name } => {
            draw_dialog(ctx, "New scope", &mut action, |ui, action| {
                ui.label("Scopes group whiteboards. You can rename and reorder them later.");
                ui.add_space(8_f32);
                let response = ui.add(
                    TextEdit::singleline(name)
                        .hint_text("Scope name")
                        .desired_width(f32::INFINITY),
                );
                if enter_pressed(ui, &response) {
                    *action = Action::CreateScope(name.clone());
                }
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Create scope", false) {
                    *action = if confirm {
                        Action::CreateScope(name.clone())
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::RenameScope { id, name } => {
            draw_dialog(ctx, "Rename scope", &mut action, |ui, action| {
                let response = ui.add(
                    TextEdit::singleline(name)
                        .hint_text("Scope name")
                        .desired_width(f32::INFINITY),
                );
                if enter_pressed(ui, &response) {
                    *action = Action::RenameScope(*id, name.clone());
                }
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Rename", false) {
                    *action = if confirm {
                        Action::RenameScope(*id, name.clone())
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::NewBoard { scope_id, name } => {
            draw_dialog(ctx, "New whiteboard", &mut action, |ui, action| {
                ui.label("Give the whiteboard a name. A new local document will be created.");
                ui.add_space(8_f32);
                let response = ui.add(
                    TextEdit::singleline(name)
                        .hint_text("Whiteboard name")
                        .desired_width(f32::INFINITY),
                );
                if enter_pressed(ui, &response) {
                    *action = Action::CreateBoard(*scope_id, name.clone());
                }
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Create whiteboard", false) {
                    *action = if confirm {
                        Action::CreateBoard(*scope_id, name.clone())
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::RenameBoard { id, name } => {
            draw_dialog(ctx, "Rename whiteboard", &mut action, |ui, action| {
                let response = ui.add(
                    TextEdit::singleline(name)
                        .hint_text("Whiteboard name")
                        .desired_width(f32::INFINITY),
                );
                if enter_pressed(ui, &response) {
                    *action = Action::RenameBoard(*id, name.clone());
                }
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Rename", false) {
                    *action = if confirm {
                        Action::RenameBoard(*id, name.clone())
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::DeleteBoard { id, name } => {
            draw_dialog(ctx, "Delete whiteboard", &mut action, |ui, action| {
                ui.label(format!("Delete “{name}”?"));
                ui.add_space(6_f32);
                ui.label(
                    RichText::new(
                        "This removes the whiteboard file from this machine. It cannot be undone.",
                    )
                    .size(12.0)
                    .color(ui.visuals().error_fg_color),
                );
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Delete", true) {
                    *action = if confirm {
                        Action::DeleteBoard(*id)
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::DeleteScope {
            id,
            name,
            board_count,
        } => {
            draw_dialog(ctx, "Delete scope", &mut action, |ui, action| {
                ui.label(format!("Delete the scope “{name}”?"));
                ui.add_space(6_f32);
                ui.label(
                    RichText::new(format!(
                        "This also deletes {board_count} whiteboard(s) stored inside it. This cannot be undone."
                    ))
                    .size(12.0)
                    .color(ui.visuals().error_fg_color),
                );
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Delete scope", true) {
                    *action = if confirm {
                        Action::DeleteScope(*id)
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::MoveBoard {
            id,
            name,
            target_scope,
        } => {
            let scopes = app
                .repo
                .as_ref()
                .map(|repo| {
                    repo.workspace()
                        .scopes
                        .iter()
                        .map(|scope| (scope.id, scope.name.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            draw_dialog(ctx, "Move whiteboard", &mut action, |ui, action| {
                ui.label(format!("Move “{name}” to another scope."));
                ui.add_space(8_f32);
                let current_name = scopes
                    .iter()
                    .find(|(scope_id, _)| scope_id == target_scope)
                    .map(|(_, scope_name)| scope_name.clone())
                    .unwrap_or_else(|| "Select scope".to_owned());
                egui::ComboBox::from_id_salt("move-board-scope")
                    .selected_text(current_name)
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for (scope_id, scope_name) in &scopes {
                            ui.selectable_value(target_scope, *scope_id, scope_name);
                        }
                    });
                ui.add_space(14_f32);
                if let Some(confirm) = footer(ui, "Move", false) {
                    *action = if confirm {
                        Action::MoveBoard(*id, *target_scope)
                    } else {
                        Action::Close
                    };
                }
            });
        }
        Dialog::Message { title, message } => {
            let title = title.clone();
            let message = message.clone();
            draw_dialog(ctx, &title, &mut action, |ui, action| {
                ui.label(message);
                ui.add_space(14_f32);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, "OK").clicked() {
                        *action = Action::Close;
                    }
                });
            });
        }
    }

    match action {
        Action::None => {
            app.ui.dialog = dialog;
        }
        Action::Close => {}
        Action::CreateScope(name) => {
            app.create_scope(name);
        }
        Action::RenameScope(id, name) => {
            app.rename_scope(id, name);
        }
        Action::CreateBoard(scope_id, name) => {
            app.create_board(ctx, scope_id, name);
        }
        Action::RenameBoard(id, name) => {
            app.rename_board(id, name);
        }
        Action::DeleteBoard(id) => {
            app.delete_board(ctx, id);
        }
        Action::DeleteScope(id) => {
            app.delete_scope(ctx, id);
        }
        Action::MoveBoard(id, target) => {
            app.move_board(id, target);
        }
    }
}

fn draw_dialog(
    ctx: &Context,
    title: &str,
    action: &mut Action,
    add_contents: impl FnOnce(&mut Ui, &mut Action),
) {
    let style = ctx.style();
    egui::Window::new(title)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .frame(
            egui::Frame::window(&style)
                .inner_margin(20)
                .corner_radius(14),
        )
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).size(18.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, icons::Icon::Close, 26.0, false, true)
                        .on_hover_text("Close")
                        .clicked()
                    {
                        *action = Action::Close;
                    }
                });
            });
            ui.add_space(8_f32);
            add_contents(ui, action);
        });
}

fn footer(ui: &mut Ui, confirm_text: &str, danger: bool) -> Option<bool> {
    let mut result = None;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let confirm = if danger {
            danger_button(ui, confirm_text)
        } else {
            primary_button(ui, confirm_text)
        };
        if confirm.clicked() {
            result = Some(true);
        }
        if secondary_button(ui, "Cancel").clicked() {
            result = Some(false);
        }
    });
    result
}

fn enter_pressed(ui: &Ui, response: &egui::Response) -> bool {
    response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter))
}
