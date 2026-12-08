use crate::app::SideboardApp;
use crate::ui::{icons, theme};
use egui::{
    Color32, Context, CornerRadius, FontId, PointerButton, Pos2, Rect, Sense, Stroke, Vec2,
};

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let Some(menu) = app.ui.context_menu.clone() else {
        return;
    };
    let preference = app.preference();
    let mut close = false;
    let x = menu
        .screen
        .x
        .min((ctx.screen_rect().right() - 236.0).max(8.0));
    let y = menu
        .screen
        .y
        .min((ctx.screen_rect().bottom() - 340.0).max(8.0));

    let response = egui::Area::new(egui::Id::new("sideboard-context-menu"))
        .fixed_pos(Pos2::new(x, y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::menu(&ctx.style())
                .fill(theme::window_fill(preference))
                .stroke(Stroke::new(1.0_f32, theme::border(preference)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(5))
                .show(ui, |ui| {
                    ui.set_min_width(214.0);
                    match menu.element {
                        Some(id) => element_menu(ui, app, preference, id, &mut close),
                        None => empty_menu(ui, app, preference, &menu, &mut close),
                    }
                });
        });
    app.ui.context_menu_rect = Some(response.response.rect);
    let outside_primary = ctx.input(|input| {
        input.pointer.button_pressed(PointerButton::Primary)
            && input
                .pointer
                .interact_pos()
                .is_some_and(|position| !response.response.rect.contains(position))
    });
    if close || outside_primary {
        app.ui.context_menu = None;
        app.ui.context_menu_rect = None;
    }
}

fn element_menu(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    preference: sideboard_storage::ThemePreference,
    id: uuid::Uuid,
    close: &mut bool,
) {
    let element = app
        .session
        .as_ref()
        .and_then(|session| session.document.find(id))
        .cloned();
    let Some(element) = element else {
        *close = true;
        return;
    };
    if element.is_text() && menu_item(ui, icons::Icon::Edit, "Edit text", false, true) {
        app.start_text_edit(id);
        *close = true;
    }
    if menu_item(ui, icons::Icon::Copy, "Duplicate", false, true) {
        app.duplicate_selection();
        *close = true;
    }
    if menu_item(ui, icons::Icon::Copy, "Copy", false, true) {
        app.copy_selection();
        *close = true;
    }
    let all_locked = app.selected_elements().iter().all(|element| element.locked);
    let lock_icon = if all_locked {
        icons::Icon::Unlock
    } else {
        icons::Icon::Lock
    };
    if menu_item(
        ui,
        lock_icon,
        if all_locked { "Unlock" } else { "Lock" },
        false,
        true,
    ) {
        app.lock_selection(!all_locked);
        *close = true;
    }
    if menu_item(ui, icons::Icon::Trash, "Delete", true, true) {
        app.delete_selection();
        *close = true;
    }
    separator(ui, preference);
    if menu_item(ui, icons::Icon::Layers, "Bring to front", false, true) {
        app.reorder_selection(crate::app::OrderAction::Front);
        *close = true;
    }
    if menu_item(ui, icons::Icon::ChevronRight, "Bring forward", false, true) {
        app.reorder_selection(crate::app::OrderAction::Forward);
        *close = true;
    }
    if menu_item(ui, icons::Icon::ChevronLeft, "Send backward", false, true) {
        app.reorder_selection(crate::app::OrderAction::Backward);
        *close = true;
    }
    if menu_item(ui, icons::Icon::Board, "Send to back", false, true) {
        app.reorder_selection(crate::app::OrderAction::Back);
        *close = true;
    }
    let selected = app.selected_elements();
    if selected.len() > 1 {
        separator(ui, preference);
        if menu_item(ui, icons::Icon::Layers, "Group", false, true) {
            app.group_selection();
            *close = true;
        }
    }
    if selected.iter().any(|element| element.group.is_some())
        && menu_item(ui, icons::Icon::Board, "Ungroup", false, true)
    {
        app.ungroup_selection();
        *close = true;
    }
}

fn empty_menu(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    preference: sideboard_storage::ThemePreference,
    menu: &crate::app::CanvasContextMenu,
    close: &mut bool,
) {
    let has_clipboard = !app.clipboard.is_empty();
    if menu_item(ui, icons::Icon::Import, "Paste", false, has_clipboard) {
        app.paste();
        *close = true;
    }
    if menu_item(ui, icons::Icon::Check, "Select all", false, true) {
        app.select_all();
        *close = true;
    }
    if menu_item(ui, icons::Icon::Text, "Add text here", false, true) {
        app.create_text_at(menu.world);
        *close = true;
    }
    separator(ui, preference);
    if menu_item(ui, icons::Icon::Fit, "Fit to content", false, true) {
        if let Some(rect) = app.ui.canvas_rect {
            app.fit_camera_to_content(sideboard_core::Vec2::new(rect.width(), rect.height()));
        }
        *close = true;
    }
    let show_grid = app
        .repo
        .as_ref()
        .map(|repo| repo.workspace().settings.show_grid)
        .unwrap_or(true);
    if menu_item(
        ui,
        icons::Icon::Grid,
        if show_grid { "Hide grid" } else { "Show grid" },
        false,
        true,
    ) {
        app.set_show_grid(!show_grid);
        *close = true;
    }
}

fn menu_item(
    ui: &mut egui::Ui,
    icon: icons::Icon,
    label: &str,
    danger: bool,
    enabled: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 27.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let dark = ui.visuals().dark_mode;
    let base = if danger {
        Color32::from_rgb(0xdc, 0x26, 0x26)
    } else if dark {
        Color32::from_rgb(0xe5, 0xe7, 0xeb)
    } else {
        Color32::from_rgb(0x1f, 0x29, 0x37)
    };
    let color = if enabled {
        base
    } else {
        base.gamma_multiply(0.4)
    };
    if enabled && response.hovered() {
        ui.painter().rect_filled(
            rect.shrink2(egui::vec2(1.0, 0.0)),
            CornerRadius::same(6),
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }
    icons::paint_icon(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 17.0, rect.center().y),
            Vec2::splat(14.0),
        ),
        icon,
        color,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        color,
    );
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn separator(ui: &mut egui::Ui, preference: sideboard_storage::ThemePreference) {
    ui.add_space(3.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::border(preference));
    ui.add_space(3.0);
}
