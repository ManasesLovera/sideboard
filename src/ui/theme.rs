use egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Margin, Stroke, Style, TextStyle, Theme,
    Visuals,
};
use sideboard_storage::ThemePreference;
use std::collections::BTreeMap;

pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0x4f, 0x46, 0xe5);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(0x81, 0x8c, 0xf8);

pub fn text_muted_from_ui(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(0x9c, 0xa3, 0xaf)
    } else {
        Color32::from_rgb(0x6b, 0x72, 0x80)
    }
}

pub fn border_from_ui(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(0x2c, 0x30, 0x38)
    } else {
        Color32::from_rgb(0xe5, 0xe7, 0xeb)
    }
}

pub fn is_dark(preference: ThemePreference) -> bool {
    matches!(preference, ThemePreference::Dark)
}

pub fn accent(preference: ThemePreference) -> Color32 {
    if is_dark(preference) {
        ACCENT_DARK
    } else {
        ACCENT_LIGHT
    }
}

pub fn accent_alpha(preference: ThemePreference, alpha: u8) -> Color32 {
    let color = accent(preference);
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn text_primary(preference: ThemePreference) -> Color32 {
    if is_dark(preference) {
        Color32::from_rgb(0xe5, 0xe7, 0xeb)
    } else {
        Color32::from_rgb(0x1f, 0x29, 0x37)
    }
}

pub fn text_muted(preference: ThemePreference) -> Color32 {
    if is_dark(preference) {
        Color32::from_rgb(0x9c, 0xa3, 0xaf)
    } else {
        Color32::from_rgb(0x6b, 0x72, 0x80)
    }
}

pub fn border(preference: ThemePreference) -> Color32 {
    if is_dark(preference) {
        Color32::from_rgb(0x2c, 0x30, 0x38)
    } else {
        Color32::from_rgb(0xe5, 0xe7, 0xeb)
    }
}

pub fn window_fill(preference: ThemePreference) -> Color32 {
    if is_dark(preference) {
        Color32::from_rgb(0x20, 0x23, 0x2a)
    } else {
        Color32::from_rgb(0xff, 0xff, 0xff)
    }
}

pub fn panel_fill(preference: ThemePreference) -> Color32 {
    if is_dark(preference) {
        Color32::from_rgb(0x19, 0x1b, 0x20)
    } else {
        Color32::from_rgb(0xf7, 0xf8, 0xfa)
    }
}

pub fn apply(ctx: &Context, preference: ThemePreference) {
    let light = build_style(false);
    let dark = build_style(true);
    ctx.set_style_of(Theme::Light, light);
    ctx.set_style_of(Theme::Dark, dark);
    ctx.set_theme(match preference {
        ThemePreference::Light => egui::ThemePreference::Light,
        ThemePreference::Dark => egui::ThemePreference::Dark,
    });
}

fn build_style(dark: bool) -> Style {
    let accent = if dark { ACCENT_DARK } else { ACCENT_LIGHT };
    let text = if dark {
        Color32::from_rgb(0xe5, 0xe7, 0xeb)
    } else {
        Color32::from_rgb(0x1f, 0x29, 0x37)
    };
    let muted = if dark {
        Color32::from_rgb(0x9c, 0xa3, 0xaf)
    } else {
        Color32::from_rgb(0x6b, 0x72, 0x80)
    };
    let border = if dark {
        Color32::from_rgb(0x2c, 0x30, 0x38)
    } else {
        Color32::from_rgb(0xe4, 0xe7, 0xec)
    };
    let panel = if dark {
        Color32::from_rgb(0x19, 0x1b, 0x20)
    } else {
        Color32::from_rgb(0xf7, 0xf8, 0xfa)
    };
    let window = if dark {
        Color32::from_rgb(0x20, 0x23, 0x2a)
    } else {
        Color32::from_rgb(0xff, 0xff, 0xff)
    };
    let surface = if dark {
        Color32::from_rgb(0x25, 0x28, 0x30)
    } else {
        Color32::from_rgb(0xf3, 0xf4, 0xf6)
    };
    let surface_hover = if dark {
        Color32::from_rgb(0x2d, 0x32, 0x40)
    } else {
        Color32::from_rgb(0xee, 0xf2, 0xff)
    };
    let surface_active = if dark {
        Color32::from_rgb(0x36, 0x3c, 0x4f)
    } else {
        Color32::from_rgb(0xe4, 0xea, 0xff)
    };

    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.dark_mode = dark;
    visuals.override_text_color = None;
    visuals.panel_fill = panel;
    visuals.window_fill = window;
    visuals.faint_bg_color = surface;
    visuals.extreme_bg_color = if dark {
        Color32::from_rgb(0x16, 0x18, 0x1d)
    } else {
        Color32::WHITE
    };
    visuals.code_bg_color = surface;
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.window_stroke = Stroke::new(1.0_f32, border);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 110 } else { 28 }),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 120 } else { 32 }),
    };
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(
        accent.r(),
        accent.g(),
        accent.b(),
        if dark { 64 } else { 42 },
    );
    visuals.selection.stroke = Stroke::new(1.0_f32, accent);
    visuals.hyperlink_color = accent;
    visuals.warn_fg_color = Color32::from_rgb(0xd9, 0x77, 0x06);
    visuals.error_fg_color = Color32::from_rgb(0xdc, 0x26, 0x26);

    visuals.widgets.noninteractive.bg_fill = surface;
    visuals.widgets.noninteractive.weak_bg_fill = surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = surface;
    visuals.widgets.inactive.weak_bg_fill = surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = surface_active;
    visuals.widgets.hovered.weak_bg_fill = surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent.gamma_multiply(0.6));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = surface_active;
    visuals.widgets.active.weak_bg_fill = surface_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, text);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.widgets.open = visuals.widgets.hovered.clone();
    visuals.button_frame = true;
    visuals.collapsing_header_frame = false;
    visuals.indent_has_left_vline = false;
    visuals.text_cursor.stroke = Stroke::new(1.5_f32, accent);
    let _ = muted;

    let mut style = Style {
        visuals,
        ..Default::default()
    };
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.interact_size = egui::vec2(32.0, 30.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.menu_margin = Margin::same(6);
    style.spacing.indent = 16.0;
    style.spacing.slider_width = 128.0;
    style.spacing.combo_width = 142.0;
    style.spacing.icon_width = 16.0;
    style.spacing.icon_width_inner = 10.0;
    style.spacing.icon_spacing = 6.0;
    style.spacing.scroll.bar_width = 7.0;
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.floating = true;
    style.text_styles = text_styles();
    style
}

fn text_styles() -> BTreeMap<TextStyle, FontId> {
    let proportional = FontFamily::Proportional;
    let monospace = FontFamily::Monospace;
    [
        (TextStyle::Heading, FontId::new(22.0, proportional.clone())),
        (TextStyle::Body, FontId::new(13.5, proportional.clone())),
        (TextStyle::Button, FontId::new(13.0, proportional.clone())),
        (TextStyle::Small, FontId::new(11.5, proportional)),
        (TextStyle::Monospace, FontId::new(13.0, monospace)),
    ]
    .into()
}
