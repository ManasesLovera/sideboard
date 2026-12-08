use crate::convert::{from_egui_vec2, from_pos2, to_color32, to_egui_vec2, to_pos2, with_opacity};
use crate::textures::TextureStore;
use egui::epaint::{PathStroke, TextShape, Vertex};
use egui::text::{LayoutJob, LayoutSection, TextFormat, TextWrapping};
use egui::{
    Align, Color32, CornerRadius, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke,
    StrokeKind,
};
use sideboard_core::geometry::clip_line_to_convex_polygon;
use sideboard_core::{
    Arrowhead, Camera, Document, Element, ElementKind, FillStyle, FontFamily as CoreFontFamily,
    FontWeight, Handle, LineStyle, Rgba, Selection, SelectionFrame, Style, TextAlign, Vec2,
};

#[derive(Clone, Debug)]
pub struct CanvasTheme {
    pub background: Color32,
    pub grid: Color32,
    pub grid_major: Color32,
    pub selection: Color32,
    pub handle_fill: Color32,
    pub marquee_fill: Color32,
    pub marquee_stroke: Color32,
    pub frame_text: Color32,
    pub placeholder_fill: Color32,
    pub placeholder_stroke: Color32,
}

impl CanvasTheme {
    pub fn light() -> Self {
        Self {
            background: Color32::from_rgb(0xfb, 0xfb, 0xfa),
            grid: Color32::from_rgb(0xef, 0xf1, 0xf4),
            grid_major: Color32::from_rgb(0xe4, 0xe7, 0xec),
            selection: Color32::from_rgb(0x4f, 0x46, 0xe5),
            handle_fill: Color32::from_rgb(0xff, 0xff, 0xff),
            marquee_fill: Color32::from_rgba_unmultiplied(0x4f, 0x46, 0xe5, 26),
            marquee_stroke: Color32::from_rgba_unmultiplied(0x4f, 0x46, 0xe5, 180),
            frame_text: Color32::from_rgb(0x6b, 0x72, 0x80),
            placeholder_fill: Color32::from_rgb(0xf0, 0xf1, 0xf4),
            placeholder_stroke: Color32::from_rgb(0xd0, 0xd4, 0xdb),
        }
    }

    pub fn dark() -> Self {
        Self {
            background: Color32::from_rgb(0x15, 0x16, 0x1a),
            grid: Color32::from_rgb(0x1f, 0x21, 0x27),
            grid_major: Color32::from_rgb(0x29, 0x2c, 0x33),
            selection: Color32::from_rgb(0x81, 0x8c, 0xf8),
            handle_fill: Color32::from_rgb(0x1c, 0x1e, 0x24),
            marquee_fill: Color32::from_rgba_unmultiplied(0x81, 0x8c, 0xf8, 30),
            marquee_stroke: Color32::from_rgba_unmultiplied(0x81, 0x8c, 0xf8, 190),
            frame_text: Color32::from_rgb(0x9c, 0xa3, 0xaf),
            placeholder_fill: Color32::from_rgb(0x20, 0x23, 0x2a),
            placeholder_stroke: Color32::from_rgb(0x34, 0x38, 0x42),
        }
    }
}

pub fn paint_grid(
    painter: &Painter,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    grid_size: f32,
    show: bool,
) {
    if !show || viewport.width() <= 0.0 || viewport.height() <= 0.0 {
        return;
    }
    let mut step = grid_size.clamp(2.0, 512.0);
    while step * camera.zoom < 7.0 {
        step *= 2.0;
    }
    let world = camera.visible_world(from_egui_vec2(viewport.size()));
    let center = from_pos2(viewport.center());
    let minor_stroke = Stroke::new(1.0_f32, theme.grid);
    let major_stroke = Stroke::new(1.0_f32, theme.grid_major);

    let start_x = (world.min.x / step).floor() * step;
    let start_y = (world.min.y / step).floor() * step;
    let mut drawn = 0usize;

    let mut x = start_x;
    while x <= world.max.x + step && drawn < 4000 {
        let screen_x = camera.world_to_screen(Vec2::new(x, 0.0), center).x;
        let major = (x / step).round().rem_euclid(5.0) < 0.5;
        painter.line_segment(
            [
                Pos2::new(screen_x, viewport.top()),
                Pos2::new(screen_x, viewport.bottom()),
            ],
            if major { major_stroke } else { minor_stroke },
        );
        x += step;
        drawn += 1;
    }

    let mut y = start_y;
    while y <= world.max.y + step && drawn < 4000 {
        let screen_y = camera.world_to_screen(Vec2::new(0.0, y), center).y;
        let major = (y / step).round().rem_euclid(5.0) < 0.5;
        painter.line_segment(
            [
                Pos2::new(viewport.left(), screen_y),
                Pos2::new(viewport.right(), screen_y),
            ],
            if major { major_stroke } else { minor_stroke },
        );
        y += step;
        drawn += 1;
    }
}

pub fn paint_document(
    painter: &Painter,
    document: &Document,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    textures: &TextureStore,
) {
    let visible = camera
        .visible_world(from_egui_vec2(viewport.size()))
        .inflate(80.0 / camera.zoom.max(0.05));
    for element in &document.elements {
        if !element.axis_aligned_bounds().intersects(visible) {
            continue;
        }
        paint_element(painter, element, camera, viewport, theme, textures);
    }
}

pub fn paint_element(
    painter: &Painter,
    element: &Element,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    textures: &TextureStore,
) {
    if element.style.opacity <= 0.001 {
        return;
    }
    let center = from_pos2(viewport.center());
    let to_screen = |world: Vec2| to_pos2(camera.world_to_screen(world, center));

    match &element.kind {
        ElementKind::Rectangle => {
            paint_rectangle(painter, element, camera, viewport, theme, &to_screen)
        }
        ElementKind::Ellipse => {
            paint_ellipse(painter, element, camera, viewport, theme, &to_screen)
        }
        ElementKind::Diamond => {
            paint_diamond(painter, element, camera, viewport, theme, &to_screen)
        }
        ElementKind::Line { points } => {
            paint_polyline(painter, element, points, false, camera, &to_screen)
        }
        ElementKind::Arrow { points } => {
            paint_polyline(painter, element, points, true, camera, &to_screen)
        }
        ElementKind::Freehand { points } => {
            paint_polyline(painter, element, points, false, camera, &to_screen)
        }
        ElementKind::Text { text } => {
            paint_text(painter, element, text, camera, viewport, &to_screen)
        }
        ElementKind::Image { mime, data, name } => paint_image(
            painter, element, mime, data, name, camera, viewport, theme, textures, &to_screen,
        ),
        ElementKind::Frame { name } => {
            paint_frame(painter, element, name, camera, theme, &to_screen)
        }
        ElementKind::Mermaid { source } => {
            paint_mermaid(painter, element, source, camera, theme, &to_screen)
        }
    }
}

fn paint_rectangle(
    painter: &Painter,
    element: &Element,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let polygon = rectangular_polygon(element);
    let screen_polygon: Vec<Pos2> = polygon.iter().map(|point| to_screen(*point)).collect();
    let unrotated = element.rotation.abs() < 1e-4;

    if element.style.fill == FillStyle::Solid {
        let fill = with_opacity(to_color32(element.style.background), element.style.opacity);
        if unrotated {
            let rect = Rect::from_min_max(screen_polygon[0], screen_polygon[2]);
            let radius = corner_radius_screen(element, camera);
            painter.rect_filled(rect, CornerRadius::same(radius), fill);
        } else {
            painter.add(Shape::convex_polygon(
                screen_polygon.clone(),
                fill,
                PathStroke::NONE,
            ));
        }
    } else if matches!(
        element.style.fill,
        FillStyle::Hachure | FillStyle::CrossHatch
    ) {
        paint_hachure(
            painter,
            element,
            camera,
            viewport,
            &polygon,
            &screen_polygon,
        );
    }

    let stroke = outline_stroke(element, camera);
    if stroke.width > 0.0 {
        if unrotated && element.style.line_style == LineStyle::Solid {
            let rect = Rect::from_min_max(screen_polygon[0], screen_polygon[2]);
            painter.rect_stroke(
                rect,
                CornerRadius::same(corner_radius_screen(element, camera)),
                stroke,
                StrokeKind::Middle,
            );
        } else {
            paint_path(
                painter,
                &screen_polygon,
                true,
                stroke,
                element.style.line_style,
            );
        }
    }

    if element.locked {
        paint_lock_badge(painter, &screen_polygon, theme);
    }
}

fn paint_ellipse(
    painter: &Painter,
    element: &Element,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let polygon = elliptical_polygon(element);
    let screen_polygon: Vec<Pos2> = polygon.iter().map(|point| to_screen(*point)).collect();
    let unrotated = element.rotation.abs() < 1e-4;
    let fill = with_opacity(to_color32(element.style.background), element.style.opacity);
    let stroke = outline_stroke(element, camera);

    if element.style.fill == FillStyle::Solid {
        if unrotated {
            painter.add(Shape::ellipse_filled(
                to_screen(element.center()),
                to_egui_vec2(Vec2::new(
                    element.w * 0.5 * camera.zoom,
                    element.h * 0.5 * camera.zoom,
                )),
                fill,
            ));
        } else {
            painter.add(Shape::convex_polygon(
                screen_polygon.clone(),
                fill,
                PathStroke::NONE,
            ));
        }
    } else if matches!(
        element.style.fill,
        FillStyle::Hachure | FillStyle::CrossHatch
    ) {
        paint_hachure(
            painter,
            element,
            camera,
            viewport,
            &polygon,
            &screen_polygon,
        );
    }

    if stroke.width > 0.0 {
        if unrotated && element.style.line_style == LineStyle::Solid {
            painter.add(Shape::ellipse_stroke(
                to_screen(element.center()),
                to_egui_vec2(Vec2::new(
                    element.w * 0.5 * camera.zoom,
                    element.h * 0.5 * camera.zoom,
                )),
                stroke,
            ));
        } else {
            paint_path(
                painter,
                &screen_polygon,
                true,
                stroke,
                element.style.line_style,
            );
        }
    }

    if element.locked {
        paint_lock_badge(painter, &screen_polygon, theme);
    }
}

fn paint_diamond(
    painter: &Painter,
    element: &Element,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let polygon = diamond_polygon(element);
    let screen_polygon: Vec<Pos2> = polygon.iter().map(|point| to_screen(*point)).collect();
    let fill = with_opacity(to_color32(element.style.background), element.style.opacity);

    if element.style.fill == FillStyle::Solid {
        painter.add(Shape::convex_polygon(
            screen_polygon.clone(),
            fill,
            PathStroke::NONE,
        ));
    } else if matches!(
        element.style.fill,
        FillStyle::Hachure | FillStyle::CrossHatch
    ) {
        paint_hachure(
            painter,
            element,
            camera,
            viewport,
            &polygon,
            &screen_polygon,
        );
    }

    let stroke = outline_stroke(element, camera);
    if stroke.width > 0.0 {
        paint_path(
            painter,
            &screen_polygon,
            true,
            stroke,
            element.style.line_style,
        );
    }
    if element.locked {
        paint_lock_badge(painter, &screen_polygon, theme);
    }
}

fn paint_polyline(
    painter: &Painter,
    element: &Element,
    points: &[Vec2],
    arrow: bool,
    camera: &Camera,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    if points.is_empty() {
        return;
    }
    let screen_points: Vec<Pos2> = points
        .iter()
        .map(|point| to_screen(element.local_to_world(*point)))
        .collect();
    let stroke = outline_stroke(element, camera);
    if stroke.width > 0.0 {
        if screen_points.len() == 1 {
            painter.circle_filled(screen_points[0], stroke.width * 0.5, stroke.color);
        } else {
            paint_path(
                painter,
                &screen_points,
                false,
                stroke,
                element.style.line_style,
            );
        }
    }
    if arrow && screen_points.len() >= 2 {
        paint_arrowhead(
            painter,
            &screen_points,
            false,
            element.style.arrow_start,
            &element.style,
            camera,
        );
        paint_arrowhead(
            painter,
            &screen_points,
            true,
            element.style.arrow_end,
            &element.style,
            camera,
        );
    }
}

fn paint_text(
    painter: &Painter,
    element: &Element,
    text: &str,
    camera: &Camera,
    _viewport: Rect,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    if text.is_empty() {
        return;
    }
    let size = element.style.font_size * camera.zoom;
    if size < 4.0 {
        return;
    }
    let family = match element.style.font_family {
        CoreFontFamily::Sans | CoreFontFamily::Hand => FontFamily::Proportional,
        CoreFontFamily::Mono => FontFamily::Monospace,
    };
    let color = to_color32(element.style.stroke);
    let mut job = LayoutJob::default();
    job.text = text.to_owned();
    job.break_on_newline = true;
    job.halign = match element.style.text_align {
        TextAlign::Left => Align::LEFT,
        TextAlign::Center => Align::Center,
        TextAlign::Right => Align::RIGHT,
    };
    job.wrap = TextWrapping {
        max_width: (element.w * camera.zoom).max(1.0),
        ..Default::default()
    };
    job.sections.push(LayoutSection {
        leading_space: 0.0,
        byte_range: 0..text.len(),
        format: TextFormat {
            font_id: FontId::new(size, family),
            color,
            ..Default::default()
        },
    });
    let galley = painter.layout_job(job);
    let anchor = to_screen(element.local_to_world(Vec2::ZERO));
    let bold = element.style.font_weight == FontWeight::Bold;
    painter.add(TextShape {
        pos: anchor,
        galley: galley.clone(),
        underline: Stroke::NONE,
        fallback_color: color,
        override_text_color: Some(color),
        opacity_factor: element.style.opacity.clamp(0.0, 1.0),
        angle: element.rotation,
    });
    if bold {
        painter.add(TextShape {
            pos: anchor + egui::vec2(0.8, 0.25),
            galley,
            underline: Stroke::NONE,
            fallback_color: color,
            override_text_color: Some(color),
            opacity_factor: element.style.opacity.clamp(0.0, 1.0),
            angle: element.rotation,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_image(
    painter: &Painter,
    element: &Element,
    _mime: &str,
    _data: &str,
    _name: &str,
    _camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
    textures: &TextureStore,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let corners = element.corners();
    let screen = [
        to_screen(corners[0]),
        to_screen(corners[1]),
        to_screen(corners[2]),
        to_screen(corners[3]),
    ];
    let tint = Color32::WHITE.gamma_multiply(element.style.opacity.clamp(0.0, 1.0));

    if let Some(texture) = textures.get(element.id) {
        let mut mesh = Mesh::with_texture(texture.id());
        mesh.indices = vec![0, 1, 2, 0, 2, 3];
        mesh.vertices = vec![
            Vertex {
                pos: screen[0],
                uv: Pos2::new(0.0, 0.0),
                color: tint,
            },
            Vertex {
                pos: screen[1],
                uv: Pos2::new(1.0, 0.0),
                color: tint,
            },
            Vertex {
                pos: screen[2],
                uv: Pos2::new(1.0, 1.0),
                color: tint,
            },
            Vertex {
                pos: screen[3],
                uv: Pos2::new(0.0, 1.0),
                color: tint,
            },
        ];
        painter.add(Shape::mesh(mesh));
        return;
    }

    painter.add(Shape::convex_polygon(
        screen.to_vec(),
        theme.placeholder_fill,
        PathStroke::new(1.0_f32, theme.placeholder_stroke),
    ));
    let center = screen
        .iter()
        .fold(Pos2::ZERO, |sum, point| sum + point.to_vec2())
        / 4.0;
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        "Image",
        FontId::proportional(12.0),
        theme.frame_text,
    );
    let _ = viewport;
}

fn paint_frame(
    painter: &Painter,
    element: &Element,
    name: &str,
    _camera: &Camera,
    theme: &CanvasTheme,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let polygon = rectangular_polygon(element);
    let screen_polygon: Vec<Pos2> = polygon.iter().map(|point| to_screen(*point)).collect();
    let mut closed = screen_polygon.clone();
    if let Some(first) = closed.first().copied() {
        closed.push(first);
    }
    let stroke = Stroke::new(
        (element.style.stroke_width * _camera.zoom).max(1.0),
        with_opacity(
            to_color32(element.style.stroke),
            element.style.opacity * 0.75,
        ),
    );
    painter.extend(Shape::dashed_line(&closed, stroke, 8.0, 6.0));
    if !name.is_empty() {
        painter.text(
            screen_polygon[0] + egui::vec2(6.0, 6.0),
            egui::Align2::LEFT_TOP,
            name,
            FontId::proportional(12.0),
            theme.frame_text,
        );
    }
}

fn paint_mermaid(
    painter: &Painter,
    element: &Element,
    source: &str,
    camera: &Camera,
    theme: &CanvasTheme,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let polygon = rectangular_polygon(element);
    let screen_polygon: Vec<Pos2> = polygon.iter().map(|point| to_screen(*point)).collect();
    painter.add(Shape::convex_polygon(
        screen_polygon.clone(),
        theme.placeholder_fill,
        PathStroke::new(1.0_f32, theme.placeholder_stroke),
    ));
    let center = screen_polygon
        .iter()
        .fold(Pos2::ZERO, |sum, point| sum + point.to_vec2())
        / 4.0;
    painter.text(
        center - egui::vec2(0.0, 10.0),
        egui::Align2::CENTER_CENTER,
        "Mermaid diagram",
        FontId::proportional(13.0),
        theme.frame_text,
    );
    painter.text(
        center + egui::vec2(0.0, 10.0),
        egui::Align2::CENTER_CENTER,
        "native rendering planned",
        FontId::proportional(10.0),
        theme.frame_text,
    );
    let _ = (source, camera, element);
}

fn paint_hachure(
    painter: &Painter,
    element: &Element,
    camera: &Camera,
    viewport: Rect,
    local_polygon: &[Vec2],
    screen_polygon: &[Pos2],
) {
    let center = from_pos2(viewport.center());
    let to_screen = |world: Vec2| to_pos2(camera.world_to_screen(world, center));
    let background = with_opacity(
        to_color32(element.style.background),
        element.style.opacity * 0.28,
    );
    painter.add(Shape::convex_polygon(
        screen_polygon.to_vec(),
        background,
        PathStroke::NONE,
    ));

    let mut min = local_polygon[0];
    let mut max = local_polygon[0];
    for point in &local_polygon[1..] {
        min = min.min(*point);
        max = max.max(*point);
    }
    let spacing = (8.0 / camera.zoom).clamp(3.0, 64.0);
    let height = (max.y - min.y).max(1.0);
    let stroke = Stroke::new(
        1.1_f32,
        with_opacity(
            to_color32(element.style.stroke),
            element.style.opacity * 0.55,
        ),
    );
    let cross = element.style.fill == FillStyle::CrossHatch;

    let mut offset = min.x - height;
    let mut drawn = 0;
    while offset < max.x && drawn < 260 {
        if let Some((a, b)) = clip_line_to_convex_polygon(
            Vec2::new(offset, min.y),
            Vec2::new(offset + height, max.y),
            local_polygon,
        ) {
            painter.line_segment([to_screen(a), to_screen(b)], stroke);
        }
        if cross {
            if let Some((a, b)) = clip_line_to_convex_polygon(
                Vec2::new(offset, max.y),
                Vec2::new(offset + height, min.y),
                local_polygon,
            ) {
                painter.line_segment([to_screen(a), to_screen(b)], stroke);
            }
        }
        offset += spacing;
        drawn += 1;
    }
}

fn paint_arrowhead(
    painter: &Painter,
    screen_points: &[Pos2],
    at_end: bool,
    arrowhead: Arrowhead,
    style: &Style,
    camera: &Camera,
) {
    if arrowhead == Arrowhead::None {
        return;
    }
    let (tip, previous) = if at_end {
        (
            *screen_points.last().unwrap(),
            screen_points[screen_points.len() - 2],
        )
    } else {
        (screen_points[0], screen_points[1])
    };
    let direction = (tip - previous).normalized();
    if direction.length_sq() < f32::EPSILON {
        return;
    }
    let size = (style.stroke_width * camera.zoom * 4.0).max(9.0);
    let color = with_opacity(to_color32(style.stroke), style.opacity);
    if arrowhead == Arrowhead::Dot {
        painter.circle_filled(tip, size * 0.32, color);
        return;
    }
    let base = tip - direction * size;
    let perpendicular = egui::vec2(-direction.y, direction.x) * (size * 0.5);
    painter.add(Shape::convex_polygon(
        vec![tip, base + perpendicular, base - perpendicular],
        color,
        PathStroke::NONE,
    ));
}

fn paint_path(
    painter: &Painter,
    points: &[Pos2],
    closed: bool,
    stroke: Stroke,
    line_style: LineStyle,
) {
    let mut path = points.to_vec();
    if closed {
        if let Some(first) = points.first().copied() {
            path.push(first);
        }
    }
    match line_style {
        LineStyle::Solid => {
            if closed {
                painter.add(Shape::closed_line(
                    points.to_vec(),
                    PathStroke::new(stroke.width, stroke.color),
                ));
            } else {
                painter.add(Shape::line(
                    path,
                    PathStroke::new(stroke.width, stroke.color),
                ));
            }
        }
        LineStyle::Dashed => {
            painter.extend(Shape::dashed_line(&path, stroke, 9.0, 6.0));
        }
        LineStyle::Dotted => {
            painter.extend(Shape::dashed_line(&path, stroke, 1.6, 4.5));
        }
    }
}

fn paint_lock_badge(painter: &Painter, screen_polygon: &[Pos2], theme: &CanvasTheme) {
    if screen_polygon.is_empty() {
        return;
    }
    let top = screen_polygon
        .iter()
        .fold(f32::INFINITY, |value, point| value.min(point.y));
    let left = screen_polygon
        .iter()
        .fold(f32::INFINITY, |value, point| value.min(point.x));
    let center = Pos2::new(left + 12.0, top + 12.0);
    painter.circle_filled(center, 8.0, theme.handle_fill);
    painter.circle_stroke(center, 8.0, Stroke::new(1.0_f32, theme.placeholder_stroke));
    painter.rect_filled(
        Rect::from_center_size(center + egui::vec2(0.0, 1.0), egui::vec2(6.0, 5.0)),
        CornerRadius::same(1),
        theme.frame_text,
    );
}

pub fn paint_selection(
    painter: &Painter,
    document: &Document,
    selection: &Selection,
    camera: &Camera,
    viewport: Rect,
    theme: &CanvasTheme,
) {
    let Some(frame) = SelectionFrame::from_document(document, selection) else {
        return;
    };
    let center = from_pos2(viewport.center());
    let to_screen = |world: Vec2| to_pos2(camera.world_to_screen(world, center));
    let frame_screen: Vec<Pos2> = frame
        .corners
        .iter()
        .map(|point| to_screen(*point))
        .collect();

    for id in selection.iter() {
        if let Some(element) = document.find(*id) {
            let corners: Vec<Pos2> = element
                .corners()
                .iter()
                .map(|point| to_screen(*point))
                .collect();
            painter.add(Shape::closed_line(
                corners,
                PathStroke::new(1.0_f32, with_opacity(theme.selection, 0.4)),
            ));
        }
    }

    painter.add(Shape::closed_line(
        frame_screen.clone(),
        PathStroke::new(1.2_f32, theme.selection),
    ));

    let editable = selection
        .iter()
        .filter_map(|id| document.find(*id))
        .any(|element| !element.locked);
    if !editable {
        return;
    }

    let top_mid = to_screen(frame.top_mid());
    let rotation_world = frame.rotation_handle(30.0 / camera.zoom.max(0.05));
    let rotation_screen = to_screen(rotation_world);
    painter.line_segment(
        [top_mid, rotation_screen],
        Stroke::new(1.2_f32, theme.selection),
    );
    painter.circle_filled(rotation_screen, 5.0, theme.handle_fill);
    painter.circle_stroke(rotation_screen, 5.0, Stroke::new(1.5_f32, theme.selection));

    for handle in Handle::RESIZE {
        let position = to_screen(frame.handle_position(handle));
        let rect = Rect::from_center_size(position, egui::vec2(8.0, 8.0));
        painter.rect_filled(rect, CornerRadius::same(2), theme.handle_fill);
        painter.rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(1.4_f32, theme.selection),
            StrokeKind::Middle,
        );
    }
}

pub fn paint_marquee(painter: &Painter, rect: Rect, theme: &CanvasTheme) {
    painter.rect_filled(rect, CornerRadius::same(2), theme.marquee_fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, theme.marquee_stroke),
        StrokeKind::Middle,
    );
}

pub fn paint_thumbnail(
    painter: &Painter,
    document: &Document,
    rect: Rect,
    theme: &CanvasTheme,
    textures: &TextureStore,
) {
    painter.rect_filled(rect, CornerRadius::same(6), theme.background);
    if let Some(bounds) = document.content_bounds() {
        let camera = Camera::fit(bounds, from_egui_vec2(rect.size()), 8.0);
        paint_document(painter, document, &camera, rect, theme, textures);
    }
}

pub fn paint_empty_canvas_hint(painter: &Painter, viewport: Rect, theme: &CanvasTheme) {
    painter.text(
        viewport.center() - egui::vec2(0.0, 18.0),
        egui::Align2::CENTER_CENTER,
        "Your canvas is empty",
        FontId::proportional(20.0),
        theme.frame_text,
    );
    painter.text(
        viewport.center() + egui::vec2(0.0, 14.0),
        egui::Align2::CENTER_CENTER,
        "Pick a tool above and start drawing",
        FontId::proportional(13.0),
        theme.frame_text,
    );
}

fn outline_stroke(element: &Element, camera: &Camera) -> Stroke {
    if element.style.stroke_width <= 0.0 {
        return Stroke::NONE;
    }
    Stroke::new(
        (element.style.stroke_width * camera.zoom).max(0.6),
        with_opacity(to_color32(element.style.stroke), element.style.opacity),
    )
}

fn corner_radius_screen(element: &Element, camera: &Camera) -> u8 {
    (element.style.corner_radius * camera.zoom)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn rectangular_polygon(element: &Element) -> Vec<Vec2> {
    vec![
        element.local_to_world(Vec2::ZERO),
        element.local_to_world(Vec2::new(element.w, 0.0)),
        element.local_to_world(Vec2::new(element.w, element.h)),
        element.local_to_world(Vec2::new(0.0, element.h)),
    ]
}

fn diamond_polygon(element: &Element) -> Vec<Vec2> {
    vec![
        element.local_to_world(Vec2::new(element.w * 0.5, 0.0)),
        element.local_to_world(Vec2::new(element.w, element.h * 0.5)),
        element.local_to_world(Vec2::new(element.w * 0.5, element.h)),
        element.local_to_world(Vec2::new(0.0, element.h * 0.5)),
    ]
}

fn elliptical_polygon(element: &Element) -> Vec<Vec2> {
    const SEGMENTS: usize = 64;
    let mut points = Vec::with_capacity(SEGMENTS);
    for index in 0..SEGMENTS {
        let angle = index as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let local = Vec2::new(
            element.w * 0.5 + element.w * 0.5 * angle.cos(),
            element.h * 0.5 + element.h * 0.5 * angle.sin(),
        );
        points.push(element.local_to_world(local));
    }
    points
}

pub fn color_from_hex(hex: &str) -> Color32 {
    let rgba = Rgba::from_hex(hex).unwrap_or(Rgba::BLACK);
    to_color32(rgba)
}
