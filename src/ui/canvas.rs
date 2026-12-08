use crate::app::SideboardApp;
use crate::tools::{Interaction, Tool};
use crate::ui::{icons, theme, toolbar};
use egui::PointerButton;
use egui::epaint::PathStroke;
use egui::{
    Align2, Color32, Context, CornerRadius, CursorIcon, Key, Margin, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, Ui,
};
use sideboard_core::element::{MIN_ELEMENT_SIZE, normalize_angle};
use sideboard_core::geometry::rotate_around;
use sideboard_core::hit_testing;
use sideboard_core::{Camera, Element, Handle, SelectionFrame, Vec2};
use sideboard_renderer::CanvasTheme;
use sideboard_renderer::convert::{from_egui_vec2, from_pos2, to_pos2};
use sideboard_storage::ThemePreference;
use std::collections::HashSet;
use uuid::Uuid;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    let preference = app.preference();
    let canvas_theme = canvas_theme(preference);
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(canvas_theme.background))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            app.ui.canvas_rect = Some(rect);
            let response = ui.allocate_rect(rect, Sense::click_and_drag());

            handle_zoom(ui, app, &response, rect);
            handle_input(ui, app, &response, rect);

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::ZERO, canvas_theme.background);
            let (show_grid, grid_size) = grid_settings(app);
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
                if !session.selection.is_empty() {
                    sideboard_renderer::paint_selection(
                        &painter,
                        &session.document,
                        &session.selection,
                        &session.document.camera,
                        rect,
                        &canvas_theme,
                    );
                }
                if session.document.elements.is_empty() && app.interaction.is_idle() {
                    sideboard_renderer::paint_empty_canvas_hint(&painter, rect, &canvas_theme);
                }
            }
            paint_interaction(ui, app, rect, &canvas_theme);
            toolbar::show_top(ctx, app, rect, preference);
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

fn grid_settings(app: &SideboardApp) -> (bool, f32) {
    app.repo
        .as_ref()
        .map(|repo| {
            (
                repo.workspace().settings.show_grid,
                repo.workspace().settings.grid_size,
            )
        })
        .unwrap_or((true, 24.0))
}

fn snap_settings(app: &SideboardApp) -> (bool, f32) {
    app.repo
        .as_ref()
        .map(|repo| {
            (
                repo.workspace().settings.snap_to_grid,
                repo.workspace().settings.grid_size,
            )
        })
        .unwrap_or((false, 24.0))
}

fn handle_zoom(ui: &mut Ui, app: &mut SideboardApp, response: &Response, rect: Rect) {
    if !response.hovered() || ui.ctx().is_pointer_over_area() {
        return;
    }
    let scroll = ui.input(|input| input.smooth_scroll_delta.y);
    if scroll.abs() < 0.01 {
        return;
    }
    let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) else {
        return;
    };
    if let Some(session) = app.session.as_mut() {
        let center = from_pos2(rect.center());
        let anchor = from_pos2(pointer);
        let factor = (scroll * 0.0015).exp().clamp(0.5, 2.0);
        session
            .document
            .camera
            .zoom_by_factor(anchor, center, factor);
    }
    app.mark_dirty();
}

fn handle_input(ui: &mut Ui, app: &mut SideboardApp, response: &Response, rect: Rect) {
    if app.ui.dialog.is_open() || app.ui.show_settings || app.ui.show_about || app.ui.show_shortcuts
    {
        return;
    }
    let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) else {
        return;
    };
    let primary_pressed = ui.input(|input| input.pointer.primary_pressed());
    let primary_down = ui.input(|input| input.pointer.primary_down());
    let primary_released = ui.input(|input| input.pointer.primary_released());
    let middle_down = ui.input(|input| input.pointer.middle_down());
    let shift = ui.input(|input| input.modifiers.shift);
    let space = ui.input(|input| input.key_down(Key::Space));
    let secondary_pressed =
        ui.input(|input| input.pointer.button_pressed(PointerButton::Secondary));
    let inside = rect.contains(pointer);
    if app.ui.context_menu.is_some() && primary_pressed {
        let inside_menu = app
            .ui
            .context_menu_rect
            .is_some_and(|menu| menu.contains(pointer));
        if !inside_menu {
            app.ui.context_menu = None;
            app.ui.context_menu_rect = None;
        }
        return;
    }
    if primary_pressed && app.text_edit.is_some() {
        let inside_editor = app
            .ui
            .text_editor_rect
            .is_some_and(|editor| editor.contains(pointer));
        if inside_editor {
            return;
        }
        app.commit_text_edit();
    }
    let Some(camera) = app.session.as_ref().map(|session| session.document.camera) else {
        return;
    };
    let center = from_pos2(rect.center());
    let world = camera.screen_to_world(from_pos2(pointer), center);
    let tolerance = 7.0 / camera.zoom;
    let (snap, grid_size) = snap_settings(app);
    let over_floating_ui = ui.ctx().is_pointer_over_area();
    if over_floating_ui && app.interaction.is_idle() {
        return;
    }

    if response.double_clicked() {
        let text_hit = app.session.as_ref().and_then(|session| {
            hit_testing::topmost_at(&session.document, world, tolerance)
                .filter(|element| element.is_text() && !element.locked)
                .map(|element| element.id)
        });
        if let Some(id) = text_hit {
            app.interaction = Interaction::Idle;
            app.start_text_edit(id);
            return;
        }
    }

    if secondary_pressed && inside && app.interaction.is_idle() {
        if app.text_edit.is_some() {
            app.commit_text_edit();
        }
        let hit = app
            .session
            .as_ref()
            .and_then(|session| hit_testing::topmost_at(&session.document, world, tolerance))
            .map(|element| element.id);
        if let Some(id) = hit {
            let ids = group_ids(app, id);
            if let Some(session) = app.session.as_mut() {
                session.selection.set(ids);
            }
        }
        app.ui.context_menu = Some(crate::app::CanvasContextMenu {
            screen: pointer,
            world,
            element: hit,
        });
        app.ui.context_menu_rect = None;
        app.interaction = Interaction::Idle;
        return;
    }

    if app.interaction.is_idle()
        && ((primary_pressed && inside && (app.tool == Tool::Hand || space))
            || (middle_down && inside))
    {
        app.interaction = Interaction::Pan;
    }

    if matches!(app.interaction, Interaction::Pan) {
        if primary_down || middle_down {
            let delta = ui.input(|input| input.pointer.delta());
            if delta.length_sq() > 0.0 {
                if let Some(session) = app.session.as_mut() {
                    session
                        .document
                        .camera
                        .pan_by_screen(Vec2::new(delta.x, delta.y));
                }
                app.mark_dirty();
            }
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            if !primary_down && !middle_down {
                app.interaction = Interaction::Idle;
            }
            return;
        }
        app.interaction = Interaction::Idle;
    }

    if primary_pressed && inside && app.interaction.is_idle() {
        begin_press(ui, app, world, pointer, shift, tolerance, snap, grid_size);
    }
    if primary_down && !app.interaction.is_idle() {
        update_interaction(app, world, shift, snap, grid_size);
    }
    if primary_released && !app.interaction.is_idle() {
        finish_interaction(ui, app, shift);
    }
    update_cursor(ui, app, response, pointer, world, tolerance, space);
}

fn begin_press(
    ui: &mut Ui,
    app: &mut SideboardApp,
    world: Vec2,
    pointer: Pos2,
    shift: bool,
    tolerance: f32,
    snap: bool,
    grid_size: f32,
) {
    let camera = app
        .session
        .as_ref()
        .map(|session| session.document.camera)
        .unwrap_or_default();
    let _ = pointer;

    match app.tool {
        Tool::Select => {
            if let Some(handle) = hit_handle(app, world, camera.zoom) {
                let frame = app.session.as_ref().and_then(|session| {
                    SelectionFrame::from_document(&session.document, &session.selection)
                });
                let originals = app.selected_editable_elements();
                let Some(frame) = frame else {
                    return;
                };
                if originals.is_empty() {
                    return;
                }
                if handle == Handle::Rotate {
                    let start_angle = (world - frame.center).angle();
                    app.interaction = Interaction::Rotate {
                        start_angle,
                        center: frame.center,
                        originals,
                    };
                } else {
                    app.interaction = Interaction::Resize {
                        handle,
                        frame,
                        originals,
                    };
                }
                return;
            }

            let hit = app.session.as_ref().and_then(|session| {
                hit_testing::topmost_at(&session.document, world, tolerance).cloned()
            });
            let Some(hit) = hit else {
                if !shift {
                    if let Some(session) = app.session.as_mut() {
                        session.selection.clear();
                    }
                }
                app.interaction = Interaction::Marquee {
                    start: world,
                    current: world,
                    additive: shift,
                };
                return;
            };

            let ids = group_ids(app, hit.id);
            if shift {
                if let Some(session) = app.session.as_mut() {
                    for id in ids {
                        session.selection.toggle(id);
                    }
                }
                return;
            }
            if let Some(session) = app.session.as_mut() {
                if !session.selection.contains(hit.id) {
                    let mut ids = ids.clone();
                    if let Some(group) = hit.group {
                        ids.extend(session.document.group_members(group));
                    }
                    session.selection.set(ids);
                } else if let Some(group) = hit.group {
                    let members = session.document.group_members(group);
                    session.selection.extend(members);
                }
            }
            let originals = app.selected_editable_elements();
            if !originals.is_empty() {
                app.interaction = Interaction::Move {
                    start: world,
                    originals,
                };
            }
        }
        Tool::Text => {
            app.create_text_at(world);
        }
        Tool::Image => {
            app.insert_image_at(ui.ctx(), world);
        }
        Tool::Eraser => {
            let mut pending = HashSet::new();
            if let Some(hit) = app
                .session
                .as_ref()
                .and_then(|session| hit_testing::topmost_at(&session.document, world, tolerance))
            {
                pending.extend(group_ids(app, hit.id));
            }
            app.interaction = Interaction::Erase { pending };
        }
        Tool::Hand | Tool::Library | Tool::Mermaid => {}
        tool => {
            let start = snap_point(world, snap, grid_size);
            let points = if tool == Tool::Freehand {
                vec![start]
            } else {
                Vec::new()
            };
            app.interaction = Interaction::Create {
                tool,
                start,
                current: start,
                points,
            };
        }
    }
}

fn update_interaction(
    app: &mut SideboardApp,
    world: Vec2,
    shift: bool,
    snap: bool,
    grid_size: f32,
) {
    match &mut app.interaction {
        Interaction::Create {
            tool,
            current,
            points,
            ..
        } => {
            let target = if *tool == Tool::Freehand {
                world
            } else {
                snap_point(world, snap, grid_size)
            };
            *current = target;
            if *tool == Tool::Freehand {
                let zoom = app
                    .session
                    .as_ref()
                    .map(|session| session.document.camera.zoom)
                    .unwrap_or(1.0);
                if points
                    .last()
                    .is_none_or(|last| last.distance(target) > 2.0 / zoom)
                {
                    points.push(target);
                }
            }
        }
        Interaction::Move { start, originals } => {
            let mut delta = world - *start;
            if shift {
                if delta.x.abs() >= delta.y.abs() {
                    delta.y = 0.0;
                } else {
                    delta.x = 0.0;
                }
            }
            if snap {
                let bounds = bounds_of_originals(originals);
                let target = snap_point(bounds.min + delta, true, grid_size);
                delta = target - bounds.min;
            }
            let Some(session) = app.session.as_mut() else {
                return;
            };
            for original in originals.iter() {
                let mut element = original.clone();
                element.translate(delta);
                session.document.replace(element);
            }
            session.dirty = true;
        }
        Interaction::Resize {
            handle,
            frame,
            originals,
        } => {
            let Some(session) = app.session.as_mut() else {
                return;
            };
            let elements = if let Some(single) = originals.first() {
                vec![resize_single(
                    single, *handle, world, shift, snap, grid_size,
                )]
            } else {
                resize_multi(originals, frame, *handle, world, shift, snap, grid_size)
            };
            for element in elements {
                session.document.replace(element);
            }
            session.dirty = true;
        }
        Interaction::Rotate {
            start_angle,
            center,
            originals,
        } => {
            let Some(session) = app.session.as_mut() else {
                return;
            };
            let mut delta = normalize_angle((world - *center).angle() - *start_angle);
            if shift {
                let step = std::f32::consts::PI / 12.0;
                delta = (delta / step).round() * step;
            }
            for element in rotate_elements(originals, *center, delta) {
                session.document.replace(element);
            }
            session.dirty = true;
        }
        Interaction::Marquee { current, .. } => {
            *current = world;
        }
        Interaction::Erase { pending } => {
            let mut additions = Vec::new();
            if let Some(session) = &app.session {
                if let Some(hit) = hit_testing::topmost_at(
                    &session.document,
                    world,
                    8.0 / session.document.camera.zoom,
                ) {
                    additions = group_ids_in(&session.document, hit.id);
                }
            }
            pending.extend(additions);
        }
        Interaction::Pan | Interaction::Idle => {}
    }
    app.autosave.mark_dirty();
}

fn finish_interaction(ui: &mut Ui, app: &mut SideboardApp, shift: bool) {
    let interaction = std::mem::take(&mut app.interaction);
    let label = match &interaction {
        Interaction::Move { .. } => "move",
        Interaction::Resize { .. } => "resize",
        Interaction::Rotate { .. } => "rotate",
        _ => "transform",
    };
    match interaction {
        Interaction::Create {
            tool,
            start,
            current,
            points,
        } => {
            let zoom = app
                .session
                .as_ref()
                .map(|session| session.document.camera.zoom)
                .unwrap_or(1.0);
            if let Some(mut element) =
                build_creation_element(app, tool, start, current, &points, shift, zoom, true)
            {
                element.style.opacity = element.style.opacity.clamp(0.0, 1.0);
                if let Some(session) = app.session.as_mut() {
                    session.selection.clear();
                }
                app.add_elements(vec![element], "draw");
                app.tool = Tool::Select;
            }
        }
        Interaction::Move { originals, .. }
        | Interaction::Resize { originals, .. }
        | Interaction::Rotate { originals, .. } => {
            let after = current_elements(app, &originals);
            app.record_replace(originals, after, label, None);
        }
        Interaction::Marquee {
            start,
            current,
            additive,
        } => {
            let rect = sideboard_core::Rect::from_points(start, current);
            if let Some(session) = &mut app.session {
                let ids = hit_testing::ids_intersecting(&session.document, rect);
                if additive {
                    session.selection.extend(ids);
                } else {
                    session.selection.set(ids);
                }
            }
        }
        Interaction::Erase { pending } => {
            app.erase_ids(pending);
        }
        Interaction::Pan | Interaction::Idle => {}
    }
    ui.ctx().request_repaint();
}

fn current_elements(app: &SideboardApp, originals: &[Element]) -> Vec<Element> {
    let Some(session) = &app.session else {
        return Vec::new();
    };
    originals
        .iter()
        .filter_map(|original| session.document.find(original.id).cloned())
        .collect()
}

fn group_ids(app: &SideboardApp, id: Uuid) -> Vec<Uuid> {
    app.session
        .as_ref()
        .map(|session| group_ids_in(&session.document, id))
        .unwrap_or_else(|| vec![id])
}

fn group_ids_in(document: &sideboard_core::Document, id: Uuid) -> Vec<Uuid> {
    if let Some(element) = document.find(id) {
        if let Some(group) = element.group {
            return document.group_members(group);
        }
    }
    vec![id]
}

fn hit_handle(app: &SideboardApp, world: Vec2, zoom: f32) -> Option<Handle> {
    let session = app.session.as_ref()?;
    let frame = SelectionFrame::from_document(&session.document, &session.selection)?;
    let editable = session
        .selection
        .iter()
        .filter_map(|id| session.document.find(*id))
        .any(|element| !element.locked);
    if !editable {
        return None;
    }
    let radius = 8.0 / zoom.max(0.05);
    for handle in Handle::RESIZE {
        if frame.handle_position(handle).distance(world) <= radius {
            return Some(handle);
        }
    }
    if frame.rotation_handle(30.0 / zoom.max(0.05)).distance(world) <= radius {
        return Some(Handle::Rotate);
    }
    None
}

fn update_cursor(
    ui: &mut Ui,
    app: &SideboardApp,
    response: &Response,
    _pointer: Pos2,
    world: Vec2,
    tolerance: f32,
    space: bool,
) {
    if !response.hovered() && app.interaction.is_idle() {
        return;
    }
    if ui.ctx().is_pointer_over_area() && app.interaction.is_idle() {
        return;
    }
    let zoom = app
        .session
        .as_ref()
        .map(|session| session.document.camera.zoom)
        .unwrap_or(1.0);
    let cursor = match &app.interaction {
        Interaction::Pan => CursorIcon::Grabbing,
        Interaction::Move { .. } => CursorIcon::Move,
        Interaction::Resize { handle, .. } => handle_cursor(*handle),
        Interaction::Rotate { .. } => CursorIcon::Grabbing,
        Interaction::Create { .. } | Interaction::Marquee { .. } | Interaction::Erase { .. } => {
            CursorIcon::Crosshair
        }
        Interaction::Idle => {
            if space || app.tool == Tool::Hand {
                CursorIcon::Grab
            } else {
                match app.tool {
                    Tool::Select => {
                        if let Some(handle) = hit_handle(app, world, zoom) {
                            if handle == Handle::Rotate {
                                CursorIcon::Grab
                            } else {
                                handle_cursor(handle)
                            }
                        } else if app.session.as_ref().is_some_and(|session| {
                            hit_testing::topmost_at(&session.document, world, tolerance).is_some()
                        }) {
                            CursorIcon::Move
                        } else {
                            CursorIcon::Default
                        }
                    }
                    Tool::Text => CursorIcon::Text,
                    Tool::Image => CursorIcon::Copy,
                    Tool::Eraser => CursorIcon::Crosshair,
                    Tool::Hand => CursorIcon::Grab,
                    _ => CursorIcon::Crosshair,
                }
            }
        }
    };
    ui.ctx().set_cursor_icon(cursor);
}

fn handle_cursor(handle: Handle) -> CursorIcon {
    match handle {
        Handle::NorthWest | Handle::SouthEast => CursorIcon::ResizeNwSe,
        Handle::NorthEast | Handle::SouthWest => CursorIcon::ResizeNeSw,
        Handle::North | Handle::South => CursorIcon::ResizeVertical,
        Handle::East | Handle::West => CursorIcon::ResizeHorizontal,
        Handle::Rotate => CursorIcon::Grab,
    }
}

fn paint_interaction(ui: &mut Ui, app: &SideboardApp, rect: Rect, canvas_theme: &CanvasTheme) {
    let Some(session) = &app.session else {
        return;
    };
    let painter = ui.painter_at(rect);
    let camera = session.document.camera;
    let center = from_pos2(rect.center());
    let shift = ui.input(|input| input.modifiers.shift);
    match &app.interaction {
        Interaction::Create {
            tool,
            start,
            current,
            points,
        } => {
            if let Some(mut element) = build_creation_element(
                app,
                *tool,
                *start,
                *current,
                points,
                shift,
                camera.zoom,
                false,
            ) {
                element.style.opacity = (element.style.opacity * 0.9).clamp(0.0, 1.0);
                sideboard_renderer::paint_element(
                    &painter,
                    &element,
                    &camera,
                    rect,
                    canvas_theme,
                    &app.textures,
                );
            }
        }
        Interaction::Marquee { start, current, .. } => {
            let a = camera.world_to_screen(*start, center);
            let b = camera.world_to_screen(*current, center);
            let screen = Rect::from_two_pos(to_pos2(a), to_pos2(b));
            sideboard_renderer::paint_marquee(&painter, screen, canvas_theme);
        }
        Interaction::Erase { pending } => {
            let color = Color32::from_rgb(0xdc, 0x26, 0x26);
            for id in pending {
                let Some(element) = session.document.find(*id) else {
                    continue;
                };
                let corners: Vec<Pos2> = element
                    .corners()
                    .iter()
                    .map(|point| to_pos2(camera.world_to_screen(*point, center)))
                    .collect();
                painter.add(Shape::convex_polygon(
                    corners.clone(),
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 42),
                    PathStroke::NONE,
                ));
                painter.add(Shape::closed_line(corners, PathStroke::new(1.5_f32, color)));
            }
        }
        _ => {}
    }
}

fn build_creation_element(
    app: &SideboardApp,
    tool: Tool,
    start: Vec2,
    current: Vec2,
    points: &[Vec2],
    shift: bool,
    zoom: f32,
    finish: bool,
) -> Option<Element> {
    let style = app.style_for_tool(tool);
    let tiny = start.distance(current) * zoom < 4.0;
    if finish && tiny {
        return default_element(app, tool, start, style);
    }
    match tool {
        Tool::Rectangle | Tool::Ellipse | Tool::Diamond | Tool::Frame => {
            let (pos, size) = rect_from_drag(start, current, shift);
            if size.x < 1.0 || size.y < 1.0 {
                return None;
            }
            Some(match tool {
                Tool::Rectangle => Element::rectangle(pos, size, style),
                Tool::Ellipse => Element::ellipse(pos, size, style),
                Tool::Diamond => Element::diamond(pos, size, style),
                Tool::Frame => Element::frame(pos, size, frame_name(app), style),
                _ => unreachable!(),
            })
        }
        Tool::Line | Tool::Arrow => {
            let end = if shift {
                snap_angle(start, current)
            } else {
                current
            };
            if start.distance(end) < 1.0 {
                return None;
            }
            Some(if tool == Tool::Arrow {
                Element::arrow(&[start, end], style)
            } else {
                Element::line(&[start, end], style)
            })
        }
        Tool::Freehand => {
            if points.len() < 2 {
                return None;
            }
            Some(Element::freehand(points, style))
        }
        _ => None,
    }
}

fn default_element(
    app: &SideboardApp,
    tool: Tool,
    start: Vec2,
    style: sideboard_core::Style,
) -> Option<Element> {
    match tool {
        Tool::Rectangle | Tool::Ellipse | Tool::Diamond => {
            let size = Vec2::new(160.0, 100.0);
            let pos = start - size * 0.5;
            Some(match tool {
                Tool::Rectangle => Element::rectangle(pos, size, style),
                Tool::Ellipse => Element::ellipse(pos, size, style),
                Tool::Diamond => Element::diamond(pos, size, style),
                _ => unreachable!(),
            })
        }
        Tool::Frame => {
            let size = Vec2::new(360.0, 240.0);
            Some(Element::frame(
                start - size * 0.5,
                size,
                frame_name(app),
                style,
            ))
        }
        Tool::Line | Tool::Arrow => {
            let end = start + Vec2::new(160.0, 0.0);
            Some(if tool == Tool::Arrow {
                Element::arrow(&[start, end], style)
            } else {
                Element::line(&[start, end], style)
            })
        }
        _ => None,
    }
}

fn frame_name(app: &SideboardApp) -> String {
    let count = app
        .session
        .as_ref()
        .map(|session| {
            session
                .document
                .elements
                .iter()
                .filter(|element| element.is_frame())
                .count()
        })
        .unwrap_or(0);
    format!("Frame {}", count + 1)
}

fn rect_from_drag(start: Vec2, current: Vec2, square: bool) -> (Vec2, Vec2) {
    let mut dx = current.x - start.x;
    let mut dy = current.y - start.y;
    if square {
        let size = dx.abs().max(dy.abs());
        dx = if dx < 0.0 { -size } else { size };
        dy = if dy < 0.0 { -size } else { size };
    }
    let a = Vec2::new(start.x + dx, start.y + dy);
    let min = start.min(a);
    let size = Vec2::new(dx.abs(), dy.abs());
    (min, size)
}

fn snap_angle(start: Vec2, current: Vec2) -> Vec2 {
    let delta = current - start;
    let length = delta.length();
    if length < f32::EPSILON {
        return current;
    }
    let step = std::f32::consts::PI / 12.0;
    let angle = (delta.angle() / step).round() * step;
    start + Vec2::new(angle.cos(), angle.sin()) * length
}

fn snap_point(point: Vec2, snap: bool, grid: f32) -> Vec2 {
    if snap {
        Vec2::new(
            (point.x / grid).round() * grid,
            (point.y / grid).round() * grid,
        )
    } else {
        point
    }
}

fn bounds_of_originals(originals: &[Element]) -> sideboard_core::Rect {
    let mut bounds = originals[0].bounds();
    for element in &originals[1..] {
        bounds = bounds.union(element.bounds());
    }
    bounds
}

fn resize_single(
    original: &Element,
    handle: Handle,
    pointer_world: Vec2,
    preserve_aspect: bool,
    snap: bool,
    grid_size: f32,
) -> Element {
    let target = snap_point(pointer_world, snap, grid_size);
    let mut local = original.world_to_local(target);
    let old_size = original.size();
    let width = old_size.x.max(MIN_ELEMENT_SIZE);
    let height = old_size.y.max(MIN_ELEMENT_SIZE);
    let anchor = handle.anchor_local(width, height);
    let (change_x, change_y) = handle.axes();

    if preserve_aspect && handle.is_corner() {
        let dx = (local.x - anchor.x).abs().max(MIN_ELEMENT_SIZE);
        let dy = (local.y - anchor.y).abs().max(MIN_ELEMENT_SIZE);
        let scale = (dx / width).max(dy / height);
        let new_width = (width * scale).max(MIN_ELEMENT_SIZE);
        let new_height = (height * scale).max(MIN_ELEMENT_SIZE);
        let sign_x = if local.x >= anchor.x { 1.0 } else { -1.0 };
        let sign_y = if local.y >= anchor.y { 1.0 } else { -1.0 };
        local.x = anchor.x + sign_x * new_width;
        local.y = anchor.y + sign_y * new_height;
    }

    let mut min = Vec2::ZERO;
    let mut max = Vec2::new(width, height);
    let left = matches!(handle, Handle::NorthWest | Handle::West | Handle::SouthWest);
    let top = matches!(
        handle,
        Handle::NorthWest | Handle::North | Handle::NorthEast
    );
    if change_x {
        if left {
            min.x = local.x.min(max.x - MIN_ELEMENT_SIZE);
        } else {
            max.x = local.x.max(min.x + MIN_ELEMENT_SIZE);
        }
    }
    if change_y {
        if top {
            min.y = local.y.min(max.y - MIN_ELEMENT_SIZE);
        } else {
            max.y = local.y.max(min.y + MIN_ELEMENT_SIZE);
        }
    }
    let new_size = max - min;
    let anchor_world = original.local_to_world(anchor);
    let new_center = new_size * 0.5;
    let new_anchor_local = anchor - min;
    let new_pos =
        anchor_world - (new_anchor_local - new_center).rotated(original.rotation) - new_center;

    let mut result = original.clone();
    result.set_pos(new_pos);
    result.set_size(new_size);
    result.scale_points(old_size, new_size);
    result
}

fn resize_multi(
    originals: &[Element],
    frame: &SelectionFrame,
    handle: Handle,
    pointer_world: Vec2,
    preserve_aspect: bool,
    snap: bool,
    grid_size: f32,
) -> Vec<Element> {
    let old = sideboard_core::Rect::from_points(frame.corners[0], frame.corners[2]);
    let target = snap_point(pointer_world, snap, grid_size);
    let mut min = old.min;
    let mut max = old.max;
    let (change_x, change_y) = handle.axes();
    let left = matches!(handle, Handle::NorthWest | Handle::West | Handle::SouthWest);
    let top = matches!(
        handle,
        Handle::NorthWest | Handle::North | Handle::NorthEast
    );
    if change_x {
        if left {
            min.x = target.x.min(max.x - MIN_ELEMENT_SIZE);
        } else {
            max.x = target.x.max(min.x + MIN_ELEMENT_SIZE);
        }
    }
    if change_y {
        if top {
            min.y = target.y.min(max.y - MIN_ELEMENT_SIZE);
        } else {
            max.y = target.y.max(min.y + MIN_ELEMENT_SIZE);
        }
    }
    let mut sx = (max.x - min.x).max(MIN_ELEMENT_SIZE) / old.width().max(MIN_ELEMENT_SIZE);
    let mut sy = (max.y - min.y).max(MIN_ELEMENT_SIZE) / old.height().max(MIN_ELEMENT_SIZE);
    if preserve_aspect && handle.is_corner() {
        let scale = sx.max(sy);
        sx = scale;
        sy = scale;
    }
    originals
        .iter()
        .map(|original| {
            let mut result = original.clone();
            let pos = Vec2::new(
                min.x + (original.x - old.min.x) * sx,
                min.y + (original.y - old.min.y) * sy,
            );
            let size = Vec2::new(
                (original.w * sx).max(MIN_ELEMENT_SIZE),
                (original.h * sy).max(MIN_ELEMENT_SIZE),
            );
            result.set_pos(pos);
            result.set_size(size);
            result.scale_points(original.size(), size);
            result
        })
        .collect()
}

fn rotate_elements(originals: &[Element], center: Vec2, delta: f32) -> Vec<Element> {
    originals
        .iter()
        .map(|original| {
            let mut result = original.clone();
            let new_center = rotate_around(original.center(), center, delta);
            result.set_rotation(original.rotation + delta);
            result.translate(new_center - original.center());
            result
        })
        .collect()
}

fn bottom_bar(ui: &mut egui::Ui, app: &mut SideboardApp, rect: Rect, preference: ThemePreference) {
    let Some(session) = &app.session else {
        return;
    };
    let zoom = session.document.camera.zoom;
    let can_undo = session.history.can_undo();
    let can_redo = session.history.can_redo();
    let undo_label = session.history.undo_label().unwrap_or("Undo").to_owned();
    let redo_label = session.history.redo_label().unwrap_or("Redo").to_owned();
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
                        egui::menu::menu_custom_button(
                            ui,
                            egui::Button::new(
                                RichText::new(format!("{:.0}%", zoom * 100.0)).size(11.0),
                            )
                            .frame(false)
                            .min_size(egui::vec2(42.0, 28.0)),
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
                        if icons::icon_button(ui, icons::Icon::Undo, 30.0, false, can_undo)
                            .on_hover_text(format!("Undo {undo_label}"))
                            .clicked()
                        {
                            app.undo(ui.ctx());
                        }
                        if icons::icon_button(ui, icons::Icon::Redo, 30.0, false, can_redo)
                            .on_hover_text(format!("Redo {redo_label}"))
                            .clicked()
                        {
                            app.redo(ui.ctx());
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

fn zoom_by(app: &mut SideboardApp, rect: Rect, factor: f32) {
    if let Some(session) = &mut app.session {
        let center = from_pos2(rect.center());
        session
            .document
            .camera
            .zoom_by_factor(center, center, factor);
    }
    app.mark_dirty();
}

fn zoom_to(app: &mut SideboardApp, rect: Rect, zoom: f32) {
    if let Some(session) = &mut app.session {
        let center = from_pos2(rect.center());
        session.document.camera.zoom_to(center, center, zoom);
    }
    app.mark_dirty();
}

fn fit_content(app: &mut SideboardApp, rect: Rect) {
    if let Some(session) = &mut app.session {
        match session.document.content_bounds() {
            Some(bounds) => {
                session.document.camera = Camera::fit(bounds, from_egui_vec2(rect.size()), 80.0);
            }
            None => {
                session.document.camera = Camera::new(Vec2::ZERO, 1.0);
            }
        }
    }
    app.mark_dirty();
}
