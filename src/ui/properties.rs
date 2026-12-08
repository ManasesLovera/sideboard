use crate::app::{AlignKind, OrderAction, SideboardApp};
use crate::ui::{icons, section_label, theme};
use egui::{Color32, Context, CornerRadius, DragValue, Pos2, RichText, ScrollArea, Stroke};
use sideboard_core::{
    Arrowhead, Element, ElementKind, FillStyle, FontFamily, FontWeight, LineStyle, Rgba, TextAlign,
    Vec2,
};
use sideboard_storage::ThemePreference;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    if app.show_dashboard || app.session.is_none() {
        return;
    }
    let Some(canvas) = app.ui.canvas_rect else {
        return;
    };
    let elements = app.selected_elements();
    if elements.is_empty() {
        return;
    }
    let preference = app.preference();
    let mut clear_selection = false;
    let position = Pos2::new(
        (canvas.right() - 294.0).max(canvas.left() + 12.0),
        canvas.top() + 74.0,
    );
    let scroll_height = (ctx.screen_rect().bottom() - position.y - 104.0).max(220.0);

    egui::Area::new(egui::Id::new("sideboard-properties"))
        .fixed_pos(position)
        .default_size(egui::vec2(294.0, scroll_height + 76.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::window_fill(preference))
                .stroke(Stroke::new(1.0_f32, theme::border(preference)))
                .corner_radius(CornerRadius::same(12))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 28,
                    spread: 0,
                    color: Color32::from_black_alpha(if theme::is_dark(preference) {
                        80
                    } else {
                        22
                    }),
                })
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.set_width(268.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Properties").size(14.0).strong());
                        if elements.len() > 1 {
                            crate::ui::badge(
                                ui,
                                elements.len().to_string(),
                                theme::accent_alpha(preference, 28),
                                theme::accent(preference),
                            );
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icons::icon_button(ui, icons::Icon::Close, 24.0, false, true)
                                .on_hover_text("Clear selection")
                                .clicked()
                            {
                                clear_selection = true;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .max_height(scroll_height)
                        .show(ui, |ui| {
                            properties_ui(ui, app, preference, &elements);
                        });
                });
        });

    if clear_selection {
        if let Some(session) = &mut app.session {
            session.selection.clear();
        }
    }
}

fn properties_ui(
    ui: &mut egui::Ui,
    app: &mut SideboardApp,
    preference: ThemePreference,
    elements: &[Element],
) {
    let single = if elements.len() == 1 {
        Some(&elements[0])
    } else {
        None
    };
    if let Some(element) = single {
        ui.label(
            RichText::new(element.kind_name().to_uppercase())
                .size(10.0)
                .strong()
                .color(theme::accent(preference)),
        );
        ui.add_space(6.0);
        section_label(ui, "Geometry");
        let mut x = element.x;
        let mut y = element.y;
        let mut width = element.w;
        let mut height = element.h;
        let mut rotation = element.rotation.to_degrees();
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("X")
                    .size(11.0)
                    .color(theme::text_muted(preference)),
            );
            changed |= ui
                .add(DragValue::new(&mut x).speed(1.0).max_decimals(1))
                .changed();
            ui.label(
                RichText::new("Y")
                    .size(11.0)
                    .color(theme::text_muted(preference)),
            );
            changed |= ui
                .add(DragValue::new(&mut y).speed(1.0).max_decimals(1))
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("W")
                    .size(11.0)
                    .color(theme::text_muted(preference)),
            );
            changed |= ui
                .add(
                    DragValue::new(&mut width)
                        .speed(1.0)
                        .range(1.0..=10000.0)
                        .max_decimals(1),
                )
                .changed();
            ui.label(
                RichText::new("H")
                    .size(11.0)
                    .color(theme::text_muted(preference)),
            );
            changed |= ui
                .add(
                    DragValue::new(&mut height)
                        .speed(1.0)
                        .range(1.0..=10000.0)
                        .max_decimals(1),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Rotation")
                    .size(11.0)
                    .color(theme::text_muted(preference)),
            );
            changed |= ui
                .add(
                    DragValue::new(&mut rotation)
                        .speed(1.0)
                        .range(-180.0..=180.0)
                        .suffix("°")
                        .max_decimals(1),
                )
                .changed();
        });
        if changed {
            app.update_single_geometry(
                element.id,
                Some(Vec2::new(x, y)),
                Some(Vec2::new(width, height)),
                Some(rotation.to_radians()),
            );
        }
        let mut locked = elements.iter().all(|element| element.locked);
        if ui.checkbox(&mut locked, "Locked").changed() {
            app.lock_selection(locked);
        }
        ui.add_space(6.0);
    } else {
        ui.label(
            RichText::new(format!("{} ELEMENTS SELECTED", elements.len()))
                .size(10.0)
                .strong()
                .color(theme::accent(preference)),
        );
        ui.add_space(6.0);
        let mut locked = elements.iter().all(|element| element.locked);
        if ui.checkbox(&mut locked, "Lock all").changed() {
            app.lock_selection(locked);
        }
    }

    section_label(ui, "Style");
    let style = elements[0].style.clone();
    let any_fillable = elements.iter().any(|element| element.is_fillable());
    let any_strokeable = elements.iter().any(|element| !element.is_image());
    let any_stroke_width = elements
        .iter()
        .any(|element| !element.is_text() && !element.is_image());
    let any_line_style = elements.iter().any(|element| {
        matches!(
            element.kind,
            ElementKind::Rectangle
                | ElementKind::Ellipse
                | ElementKind::Diamond
                | ElementKind::Line { .. }
                | ElementKind::Arrow { .. }
                | ElementKind::Freehand { .. }
        )
    });
    let any_arrow = elements
        .iter()
        .any(|element| matches!(element.kind, ElementKind::Arrow { .. }));
    let any_rectangle = elements
        .iter()
        .any(|element| matches!(element.kind, ElementKind::Rectangle));

    if any_strokeable {
        let mut stroke = to_color(style.stroke);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Stroke").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.color_edit_button_srgba(&mut stroke).changed() {
                    let value = to_rgba(stroke);
                    app.update_selected_style("stroke", "stroke", |style| style.stroke = value);
                }
            });
        });
    }
    if any_fillable {
        let mut background = to_color(style.background);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Background").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.color_edit_button_srgba(&mut background).changed() {
                    let value = to_rgba(background);
                    app.update_selected_style("fill", "background", |style| {
                        style.background = value
                    });
                }
            });
        });

        let mut fill = style.fill;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Fill").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if fill_combo(ui, &mut fill) {
                    app.update_selected_style("fill", "fill", |style| style.fill = fill);
                }
            });
        });
    }

    if any_stroke_width {
        let mut stroke_width = style.stroke_width;
        if ui
            .add(egui::Slider::new(&mut stroke_width, 0.0..=24.0).text("Stroke width"))
            .changed()
        {
            app.update_selected_style("stroke width", "stroke-width", |style| {
                style.stroke_width = stroke_width
            });
        }
    }
    let mut opacity = style.opacity * 100.0;
    if ui
        .add(
            egui::Slider::new(&mut opacity, 0.0..=100.0)
                .text("Opacity")
                .suffix("%"),
        )
        .changed()
    {
        let value = opacity / 100.0;
        app.update_selected_style("opacity", "opacity", |style| style.opacity = value);
    }
    if any_line_style {
        let mut line_style = style.line_style;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Line").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if line_combo(ui, &mut line_style) {
                    app.update_selected_style("line style", "line-style", |style| {
                        style.line_style = line_style
                    });
                }
            });
        });
    }

    if any_rectangle {
        let mut radius = style.corner_radius;
        if ui
            .add(egui::Slider::new(&mut radius, 0.0..=80.0).text("Corner radius"))
            .changed()
        {
            app.update_selected_style("corner radius", "corner-radius", |style| {
                style.corner_radius = radius
            });
        }
    }

    if any_arrow {
        let mut start = style.arrow_start;
        let mut end = style.arrow_end;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Start").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if arrow_combo(ui, &mut start) {
                    app.update_selected_style("arrowhead", "arrow-start", |style| {
                        style.arrow_start = start
                    });
                }
            });
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("End").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if arrow_combo(ui, &mut end) {
                    app.update_selected_style("arrowhead", "arrow-end", |style| {
                        style.arrow_end = end
                    });
                }
            });
        });
    }

    if elements.iter().any(|element| element.is_text()) {
        ui.add_space(6.0);
        section_label(ui, "Text");
        let mut font_size = style.font_size;
        if ui
            .add(egui::Slider::new(&mut font_size, 8.0..=96.0).text("Font size"))
            .changed()
        {
            app.update_selected_style("font size", "font-size", |style| {
                style.font_size = font_size
            });
        }
        let mut family = style.font_family;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Font").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if family_combo(ui, &mut family) {
                    app.update_selected_style("font", "font-family", |style| {
                        style.font_family = family
                    });
                }
            });
        });
        let mut weight = style.font_weight;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Weight").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if weight_combo(ui, &mut weight) {
                    app.update_selected_style("weight", "font-weight", |style| {
                        style.font_weight = weight
                    });
                }
            });
        });
        let mut align = style.text_align;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Align").size(11.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if align_combo(ui, &mut align) {
                    app.update_selected_style("text align", "text-align", |style| {
                        style.text_align = align
                    });
                }
            });
        });
        if let Some(element) = single.filter(|element| element.is_text()) {
            if crate::ui::secondary_button(ui, "Edit text on canvas").clicked() {
                app.start_text_edit(element.id);
            }
        }
    }

    if let Some(element) = single {
        if let ElementKind::Frame { name } = &element.kind {
            ui.add_space(6.0);
            section_label(ui, "Frame");
            let mut name = name.clone();
            if ui
                .add(egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY))
                .changed()
            {
                app.update_frame_name(element.id, name);
            }
        }
        if let ElementKind::Image { name, mime, .. } = &element.kind {
            ui.add_space(6.0);
            section_label(ui, "Image");
            ui.label(RichText::new(name).size(11.0));
            ui.label(
                RichText::new(mime)
                    .size(10.0)
                    .color(theme::text_muted(preference)),
            );
        }
    }

    ui.add_space(8.0);
    section_label(ui, "Arrange");
    ui.horizontal(|ui| {
        if icons::icon_button(ui, icons::Icon::Copy, 30.0, false, true)
            .on_hover_text("Duplicate")
            .clicked()
        {
            app.duplicate_selection();
        }
        if icons::icon_button(ui, icons::Icon::Trash, 30.0, false, true)
            .on_hover_text("Delete")
            .clicked()
        {
            app.delete_selection();
        }
        let all_locked = elements.iter().all(|element| element.locked);
        let lock_icon = if all_locked {
            icons::Icon::Unlock
        } else {
            icons::Icon::Lock
        };
        if icons::icon_button(ui, lock_icon, 30.0, false, true)
            .on_hover_text(if all_locked { "Unlock" } else { "Lock" })
            .clicked()
        {
            app.lock_selection(!all_locked);
        }
        if elements.len() > 1
            && icons::icon_button(ui, icons::Icon::Layers, 30.0, false, true)
                .on_hover_text("Group")
                .clicked()
        {
            app.group_selection();
        }
        if elements.iter().any(|element| element.group.is_some())
            && icons::icon_button(ui, icons::Icon::Board, 30.0, false, true)
                .on_hover_text("Ungroup")
                .clicked()
        {
            app.ungroup_selection();
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (label, action) in [
            ("Front", OrderAction::Front),
            ("Forward", OrderAction::Forward),
            ("Backward", OrderAction::Backward),
            ("Back", OrderAction::Back),
        ] {
            if ui
                .add(egui::Button::new(RichText::new(label).size(10.5)).small())
                .clicked()
            {
                app.reorder_selection(action);
            }
        }
    });

    if elements.len() > 1 {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (label, kind) in [
                ("Left", AlignKind::Left),
                ("Center", AlignKind::HorizontalCenter),
                ("Right", AlignKind::Right),
                ("Top", AlignKind::Top),
                ("Middle", AlignKind::VerticalCenter),
                ("Bottom", AlignKind::Bottom),
            ] {
                if ui
                    .add(egui::Button::new(RichText::new(label).size(10.5)).small())
                    .clicked()
                {
                    app.align_selection(kind);
                }
            }
        });
    }
}

fn to_color(color: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

fn to_rgba(color: Color32) -> Rgba {
    Rgba::new(color.r(), color.g(), color.b(), color.a())
}

fn fill_combo(ui: &mut egui::Ui, value: &mut FillStyle) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("property-fill")
        .selected_text(fill_label(*value))
        .width(118.0)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(value, FillStyle::None, "None")
                .changed();
            changed |= ui
                .selectable_value(value, FillStyle::Solid, "Solid")
                .changed();
            changed |= ui
                .selectable_value(value, FillStyle::Hachure, "Hachure")
                .changed();
            changed |= ui
                .selectable_value(value, FillStyle::CrossHatch, "Cross-hatch")
                .changed();
        });
    changed
}

fn fill_label(value: FillStyle) -> &'static str {
    match value {
        FillStyle::None => "None",
        FillStyle::Solid => "Solid",
        FillStyle::Hachure => "Hachure",
        FillStyle::CrossHatch => "Cross-hatch",
    }
}

fn line_combo(ui: &mut egui::Ui, value: &mut LineStyle) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("property-line")
        .selected_text(line_label(*value))
        .width(118.0)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(value, LineStyle::Solid, "Solid")
                .changed();
            changed |= ui
                .selectable_value(value, LineStyle::Dashed, "Dashed")
                .changed();
            changed |= ui
                .selectable_value(value, LineStyle::Dotted, "Dotted")
                .changed();
        });
    changed
}

fn line_label(value: LineStyle) -> &'static str {
    match value {
        LineStyle::Solid => "Solid",
        LineStyle::Dashed => "Dashed",
        LineStyle::Dotted => "Dotted",
    }
}

fn family_combo(ui: &mut egui::Ui, value: &mut FontFamily) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("property-family")
        .selected_text(family_label(*value))
        .width(118.0)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(value, FontFamily::Sans, "Sans")
                .changed();
            changed |= ui
                .selectable_value(value, FontFamily::Hand, "Hand")
                .changed();
            changed |= ui
                .selectable_value(value, FontFamily::Mono, "Mono")
                .changed();
        });
    changed
}

fn family_label(value: FontFamily) -> &'static str {
    match value {
        FontFamily::Sans => "Sans",
        FontFamily::Mono => "Mono",
        FontFamily::Hand => "Hand",
    }
}

fn weight_combo(ui: &mut egui::Ui, value: &mut FontWeight) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("property-weight")
        .selected_text(weight_label(*value))
        .width(118.0)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(value, FontWeight::Normal, "Normal")
                .changed();
            changed |= ui
                .selectable_value(value, FontWeight::Bold, "Bold")
                .changed();
        });
    changed
}

fn weight_label(value: FontWeight) -> &'static str {
    match value {
        FontWeight::Normal => "Normal",
        FontWeight::Bold => "Bold",
    }
}

fn align_combo(ui: &mut egui::Ui, value: &mut TextAlign) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("property-align")
        .selected_text(align_label(*value))
        .width(118.0)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(value, TextAlign::Left, "Left")
                .changed();
            changed |= ui
                .selectable_value(value, TextAlign::Center, "Center")
                .changed();
            changed |= ui
                .selectable_value(value, TextAlign::Right, "Right")
                .changed();
        });
    changed
}

fn align_label(value: TextAlign) -> &'static str {
    match value {
        TextAlign::Left => "Left",
        TextAlign::Center => "Center",
        TextAlign::Right => "Right",
    }
}

fn arrow_combo(ui: &mut egui::Ui, value: &mut Arrowhead) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("property-arrow")
        .selected_text(arrow_label(*value))
        .width(118.0)
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(value, Arrowhead::None, "None")
                .changed();
            changed |= ui
                .selectable_value(value, Arrowhead::Triangle, "Triangle")
                .changed();
            changed |= ui
                .selectable_value(value, Arrowhead::Barb, "Barb")
                .changed();
            changed |= ui.selectable_value(value, Arrowhead::Dot, "Dot").changed();
        });
    changed
}

fn arrow_label(value: Arrowhead) -> &'static str {
    match value {
        Arrowhead::None => "None",
        Arrowhead::Triangle => "Triangle",
        Arrowhead::Barb => "Barb",
        Arrowhead::Dot => "Dot",
    }
}
