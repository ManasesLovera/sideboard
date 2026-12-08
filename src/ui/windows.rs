use crate::app::SideboardApp;
use crate::ui::{icons, primary_button, secondary_button, theme};
use egui::{Align, Color32, Context, CornerRadius, FontId, Layout, RichText, Sense, Stroke};
use sideboard_storage::ThemePreference;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    if app.ui.show_settings {
        let mut open = true;
        egui::Window::new("Settings")
            .open(&mut open)
            .default_width(520.0)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| settings_ui(ui, app));
        app.ui.show_settings = open;
        if !open {
            app.persist_workspace();
        }
    }

    if app.ui.show_about {
        let mut open = true;
        egui::Window::new("About Sideboard")
            .open(&mut open)
            .default_width(420.0)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| about_ui(ui, app));
        app.ui.show_about = open;
    }

    if app.ui.show_shortcuts {
        let mut open = true;
        egui::Window::new("Keyboard shortcuts")
            .open(&mut open)
            .default_width(460.0)
            .resizable(false)
            .collapsible(false)
            .show(ctx, shortcuts_ui);
        app.ui.show_shortcuts = open;
    }
}

fn settings_ui(ui: &mut egui::Ui, app: &mut SideboardApp) {
    let preference = app.preference();

    ui.label(RichText::new("Appearance").size(14.0).strong());
    ui.add_space(6.0_f32);
    ui.horizontal(|ui| {
        theme_card(
            ui,
            app,
            ThemePreference::Light,
            "Light",
            icons::Icon::Sun,
            false,
        );
        theme_card(
            ui,
            app,
            ThemePreference::Dark,
            "Dark",
            icons::Icon::Moon,
            true,
        );
    });
    ui.add_space(16.0_f32);

    ui.separator();
    ui.add_space(8.0_f32);
    ui.label(RichText::new("Canvas").size(14.0).strong());
    ui.add_space(6.0_f32);

    let settings = app
        .repo
        .as_ref()
        .map(|repo| repo.workspace().settings.clone())
        .unwrap_or_default();
    let mut show_grid = settings.show_grid;
    if ui.checkbox(&mut show_grid, "Show grid").changed() {
        app.set_show_grid(show_grid);
    }
    let mut grid_size = settings.grid_size;
    if ui
        .add(
            egui::Slider::new(&mut grid_size, 4.0..=96.0)
                .text("Grid size")
                .suffix(" px"),
        )
        .changed()
    {
        app.set_grid_size(grid_size);
    }
    let mut snap = settings.snap_to_grid;
    if ui
        .checkbox(&mut snap, "Snap moved and drawn elements to the grid")
        .changed()
    {
        app.set_snap_to_grid(snap);
    }

    ui.add_space(16.0_f32);
    ui.separator();
    ui.add_space(8.0_f32);
    ui.label(RichText::new("Saving").size(14.0).strong());
    ui.add_space(6.0_f32);
    let mut autosave = settings.autosave_ms;
    if ui
        .add(
            egui::Slider::new(&mut autosave, 200..=5000)
                .text("Autosave delay")
                .suffix(" ms"),
        )
        .changed()
    {
        app.set_autosave_ms(autosave);
    }
    ui.label(
        RichText::new("The open whiteboard is written atomically after edits settle.")
            .size(11.0)
            .color(theme::text_muted(preference)),
    );

    ui.add_space(16.0_f32);
    ui.separator();
    ui.add_space(8.0_f32);
    ui.label(RichText::new("Workspace").size(14.0).strong());
    ui.add_space(6.0_f32);
    let mut workspace_name = app
        .repo
        .as_ref()
        .map(|repo| repo.workspace().name.clone())
        .unwrap_or_default();
    let name_response = ui.add(
        egui::TextEdit::singleline(&mut workspace_name)
            .hint_text("Workspace name")
            .desired_width(f32::INFINITY),
    );
    if name_response.changed() {
        app.rename_workspace(workspace_name);
    }
    if name_response.lost_focus() {
        app.persist_workspace();
    }

    ui.add_space(16.0_f32);
    ui.separator();
    ui.add_space(8.0_f32);
    ui.label(RichText::new("Storage").size(14.0).strong());
    ui.add_space(6.0_f32);
    let data_dir = sideboard_storage::default_data_dir();
    ui.label(
        RichText::new(data_dir.display().to_string())
            .size(11.0)
            .monospace(),
    );
    ui.horizontal(|ui| {
        if secondary_button(ui, "Open folder").clicked() {
            open_folder(&data_dir);
        }
        if secondary_button(ui, "Keyboard shortcuts").clicked() {
            app.ui.show_shortcuts = true;
        }
    });

    ui.add_space(12.0_f32);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if primary_button(ui, "Done").clicked() {
            app.ui.show_settings = false;
            app.persist_workspace();
        }
    });
}

fn theme_card(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    target: ThemePreference,
    label: &str,
    icon: icons::Icon,
    dark_preview: bool,
) {
    let selected = app.preference() == target;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(220.0, 62.0), Sense::click());
    let painter = ui.painter();
    let fill = if dark_preview {
        Color32::from_rgb(0x1b, 0x1d, 0x23)
    } else {
        Color32::from_rgb(0xfb, 0xfb, 0xfa)
    };
    painter.rect_filled(rect, CornerRadius::same(10), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            if selected { 2.0_f32 } else { 1.0_f32 },
            if selected {
                theme::accent(app.preference())
            } else {
                theme::border(app.preference())
            },
        ),
        egui::StrokeKind::Middle,
    );
    let text_color = if dark_preview {
        Color32::from_rgb(0xe5, 0xe7, 0xeb)
    } else {
        Color32::from_rgb(0x1f, 0x29, 0x37)
    };
    icons::paint_icon(
        painter,
        egui::Rect::from_center_size(
            egui::Pos2::new(rect.left() + 26.0, rect.center().y),
            egui::vec2(18.0, 18.0),
        ),
        icon,
        text_color,
    );
    painter.text(
        egui::Pos2::new(rect.left() + 46.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        text_color,
    );
    if selected {
        icons::paint_icon(
            painter,
            egui::Rect::from_center_size(
                egui::Pos2::new(rect.right() - 20.0, rect.center().y),
                egui::vec2(14.0, 14.0),
            ),
            icons::Icon::Check,
            theme::accent(app.preference()),
        );
    }
    if response.clicked() {
        app.set_theme(target);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

fn about_ui(ui: &mut egui::Ui, app: &mut SideboardApp) {
    let preference = app.preference();
    ui.vertical_centered(|ui| {
        ui.add_space(8.0_f32);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), Sense::hover());
        icons::paint_logo(
            ui.painter(),
            rect,
            theme::accent(preference),
            Color32::WHITE,
        );
        ui.add_space(10.0_f32);
        ui.label(RichText::new("Sideboard").size(22.0).strong());
        ui.label(
            RichText::new("Version 0.1.0")
                .size(11.0)
                .color(theme::text_muted(preference)),
        );
        ui.add_space(12.0_f32);
        ui.label(
            RichText::new(
                "A native, local-first infinite canvas for diagrams, sketches, and technical illustrations.",
            )
            .size(12.5),
        );
        ui.add_space(6.0_f32);
        ui.label(
            RichText::new("No accounts. No cloud. No browser engine.")
                .size(11.5)
                .color(theme::text_muted(preference)),
        );
        ui.add_space(16.0_f32);
    });
    egui::Grid::new("about-grid")
        .num_columns(2)
        .spacing([18.0, 6.0])
        .show(ui, |ui| {
            ui.label(
                RichText::new("Rust")
                    .size(11.5)
                    .color(theme::text_muted(preference)),
            );
            ui.label("Systems language");
            ui.end_row();
            ui.label(
                RichText::new("egui / eframe")
                    .size(11.5)
                    .color(theme::text_muted(preference)),
            );
            ui.label("Immediate-mode native UI");
            ui.end_row();
            ui.label(
                RichText::new("Data")
                    .size(11.5)
                    .color(theme::text_muted(preference)),
            );
            ui.label(sideboard_storage::default_data_dir().display().to_string());
            ui.end_row();
        });
    ui.add_space(16.0_f32);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if primary_button(ui, "Close").clicked() {
            app.ui.show_about = false;
        }
    });
}

fn shortcuts_ui(ui: &mut egui::Ui) {
    ui.label(
        RichText::new("These shortcuts work while no text field has focus.")
            .size(11.5)
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(10.0_f32);
    let rows = [
        ("V", "Selection"),
        ("H", "Hand / pan"),
        ("R", "Rectangle"),
        ("D", "Diamond"),
        ("O", "Ellipse"),
        ("A", "Arrow"),
        ("L", "Line"),
        ("P", "Freehand"),
        ("T", "Text"),
        ("E", "Eraser"),
        ("F", "Frame"),
        ("Ctrl/Cmd + Z", "Undo"),
        ("Ctrl/Cmd + Shift + Z", "Redo"),
        ("Ctrl/Cmd + C", "Copy"),
        ("Ctrl/Cmd + V", "Paste"),
        ("Ctrl/Cmd + D", "Duplicate"),
        ("Ctrl/Cmd + A", "Select all"),
        ("Delete", "Delete selection"),
        ("Ctrl/Cmd + S", "Save"),
        ("Ctrl/Cmd + Shift + S", "Export JSON"),
        ("Space + drag", "Temporary pan"),
        ("Wheel", "Zoom at cursor"),
        ("Escape", "Cancel / clear selection"),
    ];
    egui::Grid::new("shortcut-grid")
        .num_columns(2)
        .spacing([24.0, 6.0])
        .striped(true)
        .show(ui, |ui| {
            for (key, action) in rows {
                ui.label(RichText::new(key).size(11.5).monospace().strong());
                ui.label(RichText::new(action).size(11.5));
                ui.end_row();
            }
        });
}

fn open_folder(path: &std::path::Path) {
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
}
