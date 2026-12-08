use egui::epaint::PathStroke;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Painter, Pos2, Rect, Response, Sense, Shape,
    Stroke, StrokeKind, Ui,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Select,
    Hand,
    Rectangle,
    Diamond,
    Ellipse,
    Arrow,
    Line,
    Freehand,
    Text,
    Image,
    Eraser,
    Frame,
    Library,
    Mermaid,
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    Grid,
    Snap,
    Fit,
    Settings,
    Plus,
    Search,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    More,
    Folder,
    Board,
    Export,
    Import,
    Trash,
    Lock,
    Unlock,
    Copy,
    Layers,
    Sun,
    Moon,
    Info,
    Check,
    Close,
    Edit,
    Home,
    Sparkle,
}

pub fn icon_button(ui: &mut Ui, icon: Icon, size: f32, active: bool, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), sense);
    let theme_accent = ui.visuals().selection.stroke.color;
    let muted = ui.visuals().widgets.noninteractive.fg_stroke.color;
    let text = ui.visuals().widgets.inactive.fg_stroke.color;

    if active {
        ui.painter().rect_filled(
            rect.shrink(1.0),
            CornerRadius::same(8),
            Color32::from_rgba_unmultiplied(
                theme_accent.r(),
                theme_accent.g(),
                theme_accent.b(),
                38,
            ),
        );
    } else if response.hovered() && enabled {
        ui.painter().rect_filled(
            rect.shrink(1.0),
            CornerRadius::same(8),
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }

    let color = if !enabled {
        muted.gamma_multiply(0.55)
    } else if active {
        theme_accent
    } else {
        text
    };
    paint_icon(ui.painter(), rect, icon, color);

    if enabled && (response.hovered() || active) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    } else if !enabled && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
    }
    response
}

pub fn paint_logo(painter: &Painter, rect: Rect, accent: Color32, foreground: Color32) {
    painter.rect_filled(rect, CornerRadius::same(9), accent);
    let inner = rect.shrink(rect.width() * 0.24);
    let shelf = Stroke::new((rect.width() * 0.09).clamp(1.5, 2.8), foreground);
    painter.line_segment(
        [
            Pos2::new(inner.left(), inner.top() + inner.height() * 0.30),
            Pos2::new(inner.right(), inner.top() + inner.height() * 0.30),
        ],
        shelf,
    );
    painter.line_segment(
        [
            Pos2::new(inner.left(), inner.top() + inner.height() * 0.68),
            Pos2::new(inner.right(), inner.top() + inner.height() * 0.68),
        ],
        shelf,
    );
    painter.circle_filled(
        Pos2::new(
            inner.left() + inner.width() * 0.24,
            inner.top() + inner.height() * 0.84,
        ),
        rect.width() * 0.055,
        foreground,
    );
}

pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let square = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), egui::vec2(square, square)).shrink(square * 0.27);
    let p = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
    let width = (square * 0.065).clamp(1.25, 2.0);
    let stroke = Stroke::new(width, color);
    let path = |points: Vec<Pos2>| {
        painter.add(Shape::line(points, PathStroke::new(width, color)));
    };
    let line = |a: Pos2, b: Pos2| painter.line_segment([a, b], stroke);
    let stroke_rect = |rect: Rect, radius: u8| {
        painter.rect_stroke(rect, CornerRadius::same(radius), stroke, StrokeKind::Middle)
    };
    let circle = |center: Pos2, radius: f32| painter.circle_stroke(center, radius, stroke);

    match icon {
        Icon::Select => {
            painter.add(Shape::convex_polygon(
                vec![
                    p(0.22, 0.10),
                    p(0.22, 0.86),
                    p(0.42, 0.66),
                    p(0.56, 0.94),
                    p(0.69, 0.87),
                    p(0.55, 0.60),
                    p(0.80, 0.58),
                ],
                color,
                PathStroke::NONE,
            ));
        }
        Icon::Hand => {
            stroke_rect(Rect::from_min_max(p(0.30, 0.34), p(0.72, 0.86)), 3);
            line(p(0.38, 0.34), p(0.38, 0.18));
            line(p(0.50, 0.34), p(0.50, 0.14));
            line(p(0.62, 0.34), p(0.62, 0.18));
            line(p(0.30, 0.48), p(0.16, 0.38));
        }
        Icon::Rectangle => {
            stroke_rect(Rect::from_min_max(p(0.14, 0.20), p(0.86, 0.80)), 3);
        }
        Icon::Diamond => {
            painter.add(Shape::closed_line(
                vec![p(0.5, 0.10), p(0.90, 0.5), p(0.5, 0.90), p(0.10, 0.5)],
                PathStroke::new(width, color),
            ));
        }
        Icon::Ellipse => {
            painter.add(Shape::ellipse_stroke(
                p(0.5, 0.5),
                egui::vec2(r.width() * 0.38, r.height() * 0.29),
                stroke,
            ));
        }
        Icon::Arrow => {
            line(p(0.14, 0.82), p(0.82, 0.20));
            line(p(0.82, 0.20), p(0.60, 0.23));
            line(p(0.82, 0.20), p(0.78, 0.42));
        }
        Icon::Line => {
            line(p(0.14, 0.82), p(0.86, 0.18));
        }
        Icon::Freehand => path(vec![
            p(0.10, 0.62),
            p(0.24, 0.34),
            p(0.37, 0.68),
            p(0.50, 0.36),
            p(0.63, 0.72),
            p(0.77, 0.42),
            p(0.90, 0.54),
        ]),
        Icon::Text => {
            line(p(0.20, 0.22), p(0.80, 0.22));
            line(p(0.50, 0.22), p(0.50, 0.84));
            line(p(0.38, 0.84), p(0.62, 0.84));
        }
        Icon::Image => {
            stroke_rect(Rect::from_min_max(p(0.12, 0.18), p(0.88, 0.82)), 3);
            path(vec![
                p(0.18, 0.74),
                p(0.38, 0.50),
                p(0.52, 0.64),
                p(0.67, 0.40),
                p(0.84, 0.74),
            ]);
            painter.circle_filled(p(0.70, 0.32), square * 0.045, color);
        }
        Icon::Eraser => {
            painter.add(Shape::closed_line(
                vec![p(0.30, 0.76), p(0.58, 0.18), p(0.84, 0.34), p(0.56, 0.92)],
                PathStroke::new(width, color),
            ));
            line(p(0.35, 0.55), p(0.68, 0.72));
        }
        Icon::Frame => {
            let a = 0.18;
            let b = 0.38;
            for (from, to) in [
                (p(0.14, b), p(0.14, a)),
                (p(0.14, a), p(b, a)),
                (p(0.62, 0.14), p(0.86, 0.14)),
                (p(0.86, 0.14), p(0.86, b)),
                (p(0.14, 1.0 - b), p(0.14, 0.86)),
                (p(0.14, 0.86), p(b, 0.86)),
                (p(0.62, 0.86), p(0.86, 0.86)),
                (p(0.86, 0.86), p(0.86, 1.0 - b)),
            ] {
                line(from, to);
            }
        }
        Icon::Library => {
            for y in [0.22_f32, 0.44, 0.66] {
                stroke_rect(Rect::from_min_max(p(0.16, y), p(0.84, y + 0.15)), 2);
            }
        }
        Icon::Mermaid => {
            stroke_rect(Rect::from_min_max(p(0.08, 0.16), p(0.40, 0.40)), 2);
            stroke_rect(Rect::from_min_max(p(0.60, 0.16), p(0.92, 0.40)), 2);
            stroke_rect(Rect::from_min_max(p(0.34, 0.62), p(0.66, 0.86)), 2);
            line(p(0.40, 0.28), p(0.60, 0.28));
            line(p(0.24, 0.40), p(0.42, 0.62));
            line(p(0.76, 0.40), p(0.58, 0.62));
        }
        Icon::Undo => {
            path(vec![
                p(0.82, 0.62),
                p(0.72, 0.38),
                p(0.48, 0.28),
                p(0.24, 0.36),
            ]);
            painter.add(Shape::convex_polygon(
                vec![p(0.24, 0.36), p(0.38, 0.24), p(0.36, 0.46)],
                color,
                PathStroke::NONE,
            ));
        }
        Icon::Redo => {
            path(vec![
                p(0.18, 0.62),
                p(0.28, 0.38),
                p(0.52, 0.28),
                p(0.76, 0.36),
            ]);
            painter.add(Shape::convex_polygon(
                vec![p(0.76, 0.36), p(0.62, 0.24), p(0.64, 0.46)],
                color,
                PathStroke::NONE,
            ));
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            circle(p(0.44, 0.44), r.width() * 0.27);
            line(p(0.64, 0.64), p(0.86, 0.86));
            line(p(0.31, 0.44), p(0.57, 0.44));
            if icon == Icon::ZoomIn {
                line(p(0.44, 0.31), p(0.44, 0.57));
            }
        }
        Icon::Grid => {
            for x in [0.30_f32, 0.52, 0.74] {
                line(p(x, 0.14), p(x, 0.86));
            }
            for y in [0.30_f32, 0.52, 0.74] {
                line(p(0.14, y), p(0.86, y));
            }
        }
        Icon::Snap => {
            path(vec![
                p(0.24, 0.16),
                p(0.24, 0.56),
                p(0.30, 0.74),
                p(0.50, 0.84),
                p(0.70, 0.74),
                p(0.76, 0.56),
                p(0.76, 0.16),
            ]);
            line(p(0.24, 0.16), p(0.34, 0.16));
            line(p(0.66, 0.16), p(0.76, 0.16));
        }
        Icon::Fit => {
            let a = 0.16;
            let b = 0.40;
            line(p(0.14, b), p(0.14, a));
            line(p(0.14, a), p(b, a));
            line(p(1.0 - b, 0.14), p(0.86, 0.14));
            line(p(0.86, 0.14), p(0.86, b));
            line(p(0.14, 1.0 - b), p(0.14, 0.86));
            line(p(0.14, 0.86), p(b, 0.86));
            line(p(1.0 - b, 0.86), p(0.86, 0.86));
            line(p(0.86, 0.86), p(0.86, 1.0 - b));
        }
        Icon::Settings => {
            for (y, knob) in [(0.28_f32, 0.38_f32), (0.50, 0.64), (0.72, 0.30)] {
                line(p(0.14, y), p(0.86, y));
                painter.circle_filled(p(knob, y), square * 0.055, color);
            }
        }
        Icon::Plus => {
            line(p(0.50, 0.16), p(0.50, 0.84));
            line(p(0.16, 0.50), p(0.84, 0.50));
        }
        Icon::Search => {
            circle(p(0.42, 0.42), r.width() * 0.25);
            line(p(0.61, 0.61), p(0.84, 0.84));
        }
        Icon::ChevronDown => path(vec![p(0.24, 0.38), p(0.50, 0.64), p(0.76, 0.38)]),
        Icon::ChevronRight => path(vec![p(0.38, 0.24), p(0.64, 0.50), p(0.38, 0.76)]),
        Icon::ChevronLeft => path(vec![p(0.62, 0.24), p(0.36, 0.50), p(0.62, 0.76)]),
        Icon::More => {
            for x in [0.26_f32, 0.50, 0.74] {
                painter.circle_filled(p(x, 0.50), square * 0.048, color);
            }
        }
        Icon::Folder => {
            painter.add(Shape::closed_line(
                vec![
                    p(0.12, 0.28),
                    p(0.42, 0.28),
                    p(0.50, 0.18),
                    p(0.88, 0.18),
                    p(0.88, 0.82),
                    p(0.12, 0.82),
                ],
                PathStroke::new(width, color),
            ));
        }
        Icon::Board => {
            stroke_rect(Rect::from_min_max(p(0.12, 0.16), p(0.88, 0.84)), 3);
            line(p(0.22, 0.34), p(0.56, 0.34));
            line(p(0.22, 0.52), p(0.70, 0.52));
            line(p(0.22, 0.70), p(0.46, 0.70));
        }
        Icon::Export => {
            path(vec![
                p(0.18, 0.62),
                p(0.18, 0.84),
                p(0.82, 0.84),
                p(0.82, 0.62),
            ]);
            line(p(0.50, 0.66), p(0.50, 0.16));
            line(p(0.50, 0.16), p(0.34, 0.34));
            line(p(0.50, 0.16), p(0.66, 0.34));
        }
        Icon::Import => {
            path(vec![
                p(0.18, 0.62),
                p(0.18, 0.84),
                p(0.82, 0.84),
                p(0.82, 0.62),
            ]);
            line(p(0.50, 0.16), p(0.50, 0.64));
            line(p(0.50, 0.64), p(0.34, 0.48));
            line(p(0.50, 0.64), p(0.66, 0.48));
        }
        Icon::Trash => {
            line(p(0.16, 0.26), p(0.84, 0.26));
            line(p(0.38, 0.26), p(0.40, 0.14));
            line(p(0.62, 0.26), p(0.60, 0.14));
            line(p(0.40, 0.14), p(0.60, 0.14));
            path(vec![
                p(0.24, 0.26),
                p(0.28, 0.88),
                p(0.72, 0.88),
                p(0.76, 0.26),
            ]);
            line(p(0.42, 0.42), p(0.44, 0.74));
            line(p(0.58, 0.42), p(0.56, 0.74));
        }
        Icon::Lock => {
            stroke_rect(Rect::from_min_max(p(0.26, 0.48), p(0.74, 0.86)), 2);
            painter.add(Shape::line(
                vec![
                    p(0.36, 0.48),
                    p(0.36, 0.34),
                    p(0.5, 0.20),
                    p(0.64, 0.34),
                    p(0.64, 0.48),
                ],
                PathStroke::new(width, color),
            ));
            line(p(0.50, 0.60), p(0.50, 0.74));
        }
        Icon::Unlock => {
            stroke_rect(Rect::from_min_max(p(0.26, 0.48), p(0.74, 0.86)), 2);
            painter.add(Shape::line(
                vec![p(0.36, 0.48), p(0.36, 0.32), p(0.52, 0.20), p(0.70, 0.30)],
                PathStroke::new(width, color),
            ));
            line(p(0.50, 0.60), p(0.50, 0.74));
        }
        Icon::Copy => {
            stroke_rect(Rect::from_min_max(p(0.16, 0.16), p(0.66, 0.66)), 2);
            stroke_rect(Rect::from_min_max(p(0.34, 0.34), p(0.84, 0.84)), 2);
        }
        Icon::Layers => {
            for y in [0.18_f32, 0.40, 0.62] {
                painter.add(Shape::closed_line(
                    vec![
                        p(0.5, y),
                        p(0.86, y + 0.13),
                        p(0.5, y + 0.26),
                        p(0.14, y + 0.13),
                    ],
                    PathStroke::new(width, color),
                ));
            }
        }
        Icon::Sun => {
            circle(p(0.50, 0.50), r.width() * 0.19);
            for index in 0..8 {
                let angle = index as f32 / 8.0 * std::f32::consts::TAU;
                let inner = 0.28;
                let outer = 0.42;
                line(
                    p(0.5 + inner * angle.cos(), 0.5 + inner * angle.sin()),
                    p(0.5 + outer * angle.cos(), 0.5 + outer * angle.sin()),
                );
            }
        }
        Icon::Moon => {
            let mut points = Vec::new();
            for index in 0..18 {
                let angle = -1.2 + index as f32 / 17.0 * 3.6;
                points.push(p(0.5 + 0.34 * angle.cos(), 0.5 + 0.34 * angle.sin()));
            }
            for index in 0..14 {
                let angle = 2.5 - index as f32 / 13.0 * 3.2;
                points.push(p(0.66 + 0.26 * angle.cos(), 0.46 + 0.30 * angle.sin()));
            }
            painter.add(Shape::convex_polygon(points, color, PathStroke::NONE));
        }
        Icon::Info => {
            circle(p(0.50, 0.50), r.width() * 0.36);
            painter.circle_filled(p(0.50, 0.30), square * 0.040, color);
            line(p(0.50, 0.44), p(0.50, 0.70));
        }
        Icon::Check => path(vec![p(0.18, 0.52), p(0.42, 0.76), p(0.84, 0.24)]),
        Icon::Close => {
            line(p(0.22, 0.22), p(0.78, 0.78));
            line(p(0.78, 0.22), p(0.22, 0.78));
        }
        Icon::Edit => {
            painter.add(Shape::closed_line(
                vec![
                    p(0.18, 0.72),
                    p(0.24, 0.54),
                    p(0.66, 0.12),
                    p(0.86, 0.32),
                    p(0.44, 0.74),
                ],
                PathStroke::new(width, color),
            ));
            line(p(0.24, 0.54), p(0.44, 0.74));
        }
        Icon::Home => {
            path(vec![
                p(0.16, 0.50),
                p(0.50, 0.16),
                p(0.84, 0.50),
                p(0.84, 0.84),
                p(0.62, 0.84),
                p(0.62, 0.60),
                p(0.38, 0.60),
                p(0.38, 0.84),
                p(0.16, 0.84),
                p(0.16, 0.50),
            ]);
        }
        Icon::Sparkle => {
            let _ = Align2::CENTER_CENTER;
            let _ = FontId::proportional(1.0);
            painter.add(Shape::convex_polygon(
                vec![
                    p(0.50, 0.10),
                    p(0.58, 0.42),
                    p(0.90, 0.50),
                    p(0.58, 0.58),
                    p(0.50, 0.90),
                    p(0.42, 0.58),
                    p(0.10, 0.50),
                    p(0.42, 0.42),
                ],
                color,
                PathStroke::NONE,
            ));
        }
    }
}
