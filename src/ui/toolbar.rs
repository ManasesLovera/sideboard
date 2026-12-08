use crate::app::SideboardApp;
use crate::tools::Tool;
use crate::ui::{icons, theme};
use egui::{Color32, Context, CornerRadius, Margin, Pos2, Rect, Stroke};
use sideboard_storage::ThemePreference;

pub fn show_top(ctx: &Context, app: &mut SideboardApp, canvas: Rect, preference: ThemePreference) {
    let width = if app.ui.toolbar_width > 0.0 {
        app.ui.toolbar_width
    } else {
        620.0
    };
    let position = Pos2::new(canvas.center().x - width * 0.5, canvas.top() + 14.0);
    let response = egui::Area::new(egui::Id::new("canvas-top-toolbar"))
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::window_fill(preference))
                .stroke(Stroke::new(1.0_f32, theme::border(preference)))
                .corner_radius(CornerRadius::same(13))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 26,
                    spread: 0,
                    color: Color32::from_black_alpha(if theme::is_dark(preference) {
                        90
                    } else {
                        24
                    }),
                })
                .inner_margin(Margin::symmetric(6, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (index, tool) in Tool::ORDER.iter().enumerate() {
                            if matches!(index, 2 | 5 | 7 | 9 | 12) {
                                separator(ui);
                            }
                            let enabled = !tool.planned();
                            let response = icons::icon_button(
                                ui,
                                tool_icon(*tool),
                                38.0,
                                app.tool == *tool,
                                enabled,
                            );
                            let tooltip = if tool.planned() {
                                format!("{} · planned for a later iteration", tool.label())
                            } else if let Some(shortcut) = tool.shortcut() {
                                format!("{}  ({shortcut})", tool.label())
                            } else {
                                tool.label().to_owned()
                            };
                            let response = response.on_hover_text(tooltip);
                            if response.clicked() && enabled {
                                if app.text_edit.is_some() {
                                    app.commit_text_edit();
                                }
                                app.tool = *tool;
                            }
                        }
                    });
                });
        });
    let measured = response.response.rect.width();
    if measured > 1.0 && (measured - app.ui.toolbar_width).abs() > 0.5 {
        app.ui.toolbar_width = measured;
    }
}

fn separator(ui: &mut egui::Ui) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 22.0), egui::Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color),
    );
    ui.add_space(2.0);
}

fn tool_icon(tool: Tool) -> icons::Icon {
    match tool {
        Tool::Select => icons::Icon::Select,
        Tool::Hand => icons::Icon::Hand,
        Tool::Rectangle => icons::Icon::Rectangle,
        Tool::Diamond => icons::Icon::Diamond,
        Tool::Ellipse => icons::Icon::Ellipse,
        Tool::Arrow => icons::Icon::Arrow,
        Tool::Line => icons::Icon::Line,
        Tool::Freehand => icons::Icon::Freehand,
        Tool::Text => icons::Icon::Text,
        Tool::Image => icons::Icon::Image,
        Tool::Eraser => icons::Icon::Eraser,
        Tool::Frame => icons::Icon::Frame,
        Tool::Library => icons::Icon::Library,
        Tool::Mermaid => icons::Icon::Mermaid,
    }
}
