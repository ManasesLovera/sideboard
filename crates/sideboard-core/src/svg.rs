use crate::color::Rgba;
use crate::document::Document;
use crate::element::{
    Arrowhead, Element, ElementKind, FillStyle, FontFamily, FontWeight, LineStyle, Style, TextAlign,
};
use crate::geometry::{Rect, Vec2};
use std::fmt::Write;

#[derive(Clone, Debug)]
pub struct SvgOptions {
    /// Padding around the document content in world units.
    pub padding: f32,
    /// Canvas background. `None` leaves the SVG transparent.
    pub background: Option<Rgba>,
    /// Multiplier applied to the output pixel dimensions.
    pub scale: f32,
}

impl Default for SvgOptions {
    fn default() -> Self {
        Self {
            padding: 48.0,
            background: Some(Rgba::WHITE),
            scale: 1.0,
        }
    }
}

/// Render a document to a standalone SVG string. The document's elements are
/// placed in world coordinates; the viewBox frames the content bounds.
pub fn to_svg(document: &Document, options: &SvgOptions) -> String {
    let content = document
        .content_bounds()
        .unwrap_or_else(|| Rect::from_center_size(Vec2::ZERO, Vec2::new(800.0, 600.0)));
    let padding = options.padding.max(0.0);
    let scale = options.scale.clamp(0.05, 16.0);
    let view = content.inflate(padding);
    let width = (view.width() * scale).max(1.0);
    let height = (view.height() * scale).max(1.0);

    let mut svg = String::with_capacity(1024 + document.elements.len() * 256);
    write!(
        svg,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.2}\" height=\"{:.2}\" viewBox=\"{} {} {} {}\">\n",
        width,
        height,
        num(view.min.x),
        num(view.min.y),
        num(view.width()),
        num(view.height())
    )
    .ok();

    if let Some(background) = options.background {
        write!(
            svg,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"{}/>\n",
            num(view.min.x),
            num(view.min.y),
            num(view.width()),
            num(view.height()),
            hex(background),
            opacity_attr("fill-opacity", background)
        )
        .ok();
    }

    for element in &document.elements {
        write_element(&mut svg, element);
    }

    svg.push_str("</svg>\n");
    svg
}

fn write_element(svg: &mut String, element: &Element) {
    if element.style.opacity <= 0.001 {
        return;
    }
    let center = element.local_center();
    let rotation = element.rotation.to_degrees();
    write!(
        svg,
        "<g transform=\"translate({} {}) rotate({} {} {})\"{}>\n",
        num(element.x),
        num(element.y),
        num(rotation),
        num(center.x),
        num(center.y),
        opacity_attr(
            "opacity",
            Rgba::new(
                255,
                255,
                255,
                (element.style.opacity.clamp(0.0, 1.0) * 255.0) as u8
            )
        )
    )
    .ok();

    write_fill_def(svg, element);

    match &element.kind {
        ElementKind::Rectangle => write_rectangle(svg, element),
        ElementKind::Ellipse => write_ellipse(svg, element),
        ElementKind::Diamond => write_diamond(svg, element),
        ElementKind::Line { points } => write_polyline(svg, element, points, false),
        ElementKind::Arrow { points } => write_polyline(svg, element, points, true),
        ElementKind::Freehand { points } => write_polyline(svg, element, points, false),
        ElementKind::Text { text } => write_text(svg, element, text),
        ElementKind::Image {
            mime, data, name, ..
        } => write_image(svg, element, mime, data, name),
        ElementKind::Frame { name } => write_frame(svg, element, name),
        ElementKind::Mermaid { source } => write_mermaid(svg, element, source),
    }

    svg.push_str("</g>\n");
}

fn write_rectangle(svg: &mut String, element: &Element) {
    let radius = element
        .style
        .corner_radius
        .clamp(0.0, element.w.min(element.h) * 0.5);
    write!(
        svg,
        "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"{}\"{}{}/>\n",
        num(element.w),
        num(element.h),
        num(radius),
        fill_attrs(element),
        stroke_attrs(&element.style)
    )
    .ok();
}

fn write_ellipse(svg: &mut String, element: &Element) {
    write!(
        svg,
        "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"{}{}/>\n",
        num(element.w * 0.5),
        num(element.h * 0.5),
        num(element.w * 0.5),
        num(element.h * 0.5),
        fill_attrs(element),
        stroke_attrs(&element.style)
    )
    .ok();
}

fn write_diamond(svg: &mut String, element: &Element) {
    write!(
        svg,
        "<polygon points=\"{},0 {},{} {},{} 0,{}\"{}{}/>\n",
        num(element.w * 0.5),
        num(element.w),
        num(element.h * 0.5),
        num(element.w * 0.5),
        num(element.h),
        num(element.h * 0.5),
        fill_attrs(element),
        stroke_attrs(&element.style)
    )
    .ok();
}

fn write_polyline(svg: &mut String, element: &Element, points: &[Vec2], arrow: bool) {
    if points.is_empty() {
        return;
    }
    let points_attr = points
        .iter()
        .map(|point| format!("{},{}", num(point.x), num(point.y)))
        .collect::<Vec<_>>()
        .join(" ");
    write!(
        svg,
        "<polyline points=\"{}\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{}/>\n",
        points_attr,
        stroke_attrs(&element.style)
    )
    .ok();

    if arrow {
        if let Some(head) = arrowhead_points(points, false, element) {
            write!(
                svg,
                "<polygon points=\"{}\" fill=\"{}\" stroke=\"none\"/>\n",
                head,
                hex(element.style.stroke)
            )
            .ok();
        }
        if let Some(head) = arrowhead_points(points, true, element) {
            write!(
                svg,
                "<polygon points=\"{}\" fill=\"{}\" stroke=\"none\"/>\n",
                head,
                hex(element.style.stroke)
            )
            .ok();
        }
    }
}

fn arrowhead_points(points: &[Vec2], at_end: bool, element: &Element) -> Option<String> {
    let arrowhead = if at_end {
        element.style.arrow_end
    } else {
        element.style.arrow_start
    };
    if arrowhead == Arrowhead::None {
        return None;
    }
    let (tip, previous) = if at_end {
        (
            points.last().copied()?,
            points.get(points.len().checked_sub(2)?).copied()?,
        )
    } else {
        (points.first().copied()?, points.get(1).copied()?)
    };
    let direction = (tip - previous).normalized();
    if direction.length_sq() < f32::EPSILON {
        return None;
    }
    let size = (element.style.stroke_width * 4.0).max(10.0);
    if arrowhead == Arrowhead::Dot {
        return Some(format!(
            "{},{} {},{} {},{}",
            num(tip.x - size * 0.5),
            num(tip.y),
            num(tip.x),
            num(tip.y - size * 0.5),
            num(tip.x + size * 0.5),
            num(tip.y)
        ));
    }
    let base = tip - direction * size;
    let perpendicular = Vec2::new(-direction.y, direction.x) * (size * 0.5);
    let left = base + perpendicular;
    let right = base - perpendicular;
    Some(format!(
        "{},{} {},{} {},{}",
        num(tip.x),
        num(tip.y),
        num(left.x),
        num(left.y),
        num(right.x),
        num(right.y)
    ))
}

fn write_text(svg: &mut String, element: &Element, text: &str) {
    if text.is_empty() {
        return;
    }
    let family = match element.style.font_family {
        FontFamily::Sans => "sans-serif",
        FontFamily::Mono => "monospace",
        FontFamily::Hand => "cursive",
    };
    let weight = match element.style.font_weight {
        FontWeight::Normal => "normal",
        FontWeight::Bold => "bold",
    };
    let (anchor, x) = match element.style.text_align {
        TextAlign::Left => ("start", 0.0),
        TextAlign::Center => ("middle", element.w * 0.5),
        TextAlign::Right => ("end", element.w),
    };
    let line_height = element.style.font_size * 1.25;
    write!(
        svg,
        "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" text-anchor=\"{}\" fill=\"{}\"{} xml:space=\"preserve\">",
        num(x),
        num(element.style.font_size),
        family,
        num(element.style.font_size),
        weight,
        anchor,
        hex(element.style.stroke),
        opacity_attr("fill-opacity", element.style.stroke)
    )
    .ok();
    for (index, line) in text.lines().enumerate() {
        let y = element.style.font_size + index as f32 * line_height;
        write!(
            svg,
            "<tspan x=\"{}\" y=\"{}\">{}</tspan>",
            num(x),
            num(y),
            escape_xml(line)
        )
        .ok();
    }
    svg.push_str("</text>\n");
}

fn write_image(svg: &mut String, element: &Element, mime: &str, data: &str, name: &str) {
    if data.is_empty() {
        return;
    }
    write!(
        svg,
        "<image x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"data:{};base64,{}\"><title>{}</title></image>\n",
        num(element.w),
        num(element.h),
        escape_xml_attr(mime),
        data,
        escape_xml(name)
    )
    .ok();
}

fn write_frame(svg: &mut String, element: &Element, name: &str) {
    let radius = element
        .style
        .corner_radius
        .clamp(0.0, element.w.min(element.h) * 0.5);
    write!(
        svg,
        "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-dasharray=\"8 6\"/>\n",
        num(element.w),
        num(element.h),
        num(radius),
        hex(element.style.stroke),
        num(element.style.stroke_width.max(1.0))
    )
    .ok();
    if !name.is_empty() {
        write!(
            svg,
            "<text x=\"8\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"{}\">{}</text>\n",
            num(14.0_f32.max(element.style.stroke_width * 6.0)),
            hex(element.style.stroke),
            escape_xml(name)
        )
        .ok();
    }
}

fn write_mermaid(svg: &mut String, element: &Element, source: &str) {
    write!(
        svg,
        "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"#f4f6fa\" stroke=\"{}\" stroke-width=\"1.5\"/>\n",
        num(element.w),
        num(element.h),
        hex(element.style.stroke)
    )
    .ok();
    let first_line = source.lines().next().unwrap_or("Mermaid diagram");
    write!(
        svg,
        "<text x=\"{}\" y=\"28\" font-family=\"monospace\" font-size=\"14\" fill=\"{}\" text-anchor=\"middle\">Mermaid</text>\n",
        num(element.w * 0.5),
        hex(element.style.stroke)
    )
    .ok();
    write!(
        svg,
        "<text x=\"{}\" y=\"50\" font-family=\"monospace\" font-size=\"11\" fill=\"#6b7280\" text-anchor=\"middle\">{}</text>\n",
        num(element.w * 0.5),
        escape_xml(first_line)
    )
    .ok();
}

fn write_fill_def(svg: &mut String, element: &Element) {
    if !matches!(
        element.style.fill,
        FillStyle::Hachure | FillStyle::CrossHatch
    ) || !element.is_fillable()
    {
        return;
    }
    let cross = element.style.fill == FillStyle::CrossHatch;
    let id = format!("sb-hatch-{}", element.id);
    write!(
        svg,
        "<defs><pattern id=\"{}\" width=\"10\" height=\"10\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\">\
         <rect width=\"10\" height=\"10\" fill=\"{}\"{}/>\
         <path d=\"M 0 0 L 0 10\" stroke=\"{}\" stroke-width=\"1.2\"{}/>\
         {}</pattern></defs>\n",
        id,
        hex(element.style.background),
        opacity_attr("fill-opacity", element.style.background),
        hex(element.style.stroke),
        opacity_attr("stroke-opacity", element.style.stroke),
        if cross {
            format!(
                "<path d=\"M 0 0 L 10 0\" stroke=\"{}\" stroke-width=\"1.2\"{}/>",
                hex(element.style.stroke),
                opacity_attr("stroke-opacity", element.style.stroke)
            )
        } else {
            String::new()
        }
    )
    .ok();
}

fn fill_attrs(element: &Element) -> String {
    match element.style.fill {
        FillStyle::None => " fill=\"none\"".to_owned(),
        FillStyle::Solid => format!(
            " fill=\"{}\"{}",
            hex(element.style.background),
            opacity_attr("fill-opacity", element.style.background)
        ),
        FillStyle::Hachure | FillStyle::CrossHatch => {
            format!(" fill=\"url(#sb-hatch-{})\"", element.id)
        }
    }
}

fn stroke_attrs(style: &Style) -> String {
    let dash = match style.line_style {
        LineStyle::Solid => String::new(),
        LineStyle::Dashed => " stroke-dasharray=\"10 7\"".to_owned(),
        LineStyle::Dotted => " stroke-dasharray=\"2 5\"".to_owned(),
    };
    format!(
        " stroke=\"{}\" stroke-width=\"{}\"{}{}",
        hex(style.stroke),
        num(style.stroke_width.max(0.0)),
        opacity_attr("stroke-opacity", style.stroke),
        dash
    )
}

fn opacity_attr(name: &str, color: Rgba) -> String {
    if color.a == 255 {
        String::new()
    } else {
        format!(" {}=\"{:.4}\"", name, color.a as f32 / 255.0)
    }
}

fn hex(color: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn num(value: f32) -> String {
    let mut text = format!("{value:.3}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" { "0".to_owned() } else { text }
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn escape_xml_attr(text: &str) -> String {
    escape_xml(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Element, Style};

    #[test]
    fn svg_contains_shapes_and_escaped_text() {
        let mut doc = Document::new("export");
        doc.add(Element::rectangle(
            Vec2::new(10.0, 10.0),
            Vec2::new(100.0, 50.0),
            Style::default(),
        ));
        doc.add(Element::ellipse(
            Vec2::new(150.0, 10.0),
            Vec2::new(80.0, 80.0),
            Style::default(),
        ));
        doc.add(Element::new_text(
            Vec2::new(20.0, 120.0),
            "A < B & C",
            20.0,
            Style::text_default(20.0),
        ));
        doc.add(Element::image(
            Vec2::ZERO,
            Vec2::new(10.0, 10.0),
            "image/png",
            "abc123",
            "tiny.png",
            Style::default(),
        ));
        let svg = to_svg(&doc, &SvgOptions::default());
        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<rect"));
        assert!(svg.contains("<ellipse"));
        assert!(svg.contains("A &lt; B &amp; C"));
        assert!(svg.contains("data:image/png;base64,abc123"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn view_box_covers_content_and_padding() {
        let mut doc = Document::new("export");
        doc.add(Element::rectangle(
            Vec2::new(100.0, 100.0),
            Vec2::new(200.0, 100.0),
            Style::default(),
        ));
        let svg = to_svg(
            &doc,
            &SvgOptions {
                padding: 50.0,
                background: Some(Rgba::WHITE),
                scale: 2.0,
            },
        );
        assert!(svg.contains("width=\"600.00\""));
        assert!(svg.contains("height=\"400.00\""));
        assert!(svg.contains("viewBox=\"50 50 300 200\""));
    }

    #[test]
    fn rotation_and_arrowheads_are_emitted() {
        let mut doc = Document::new("export");
        let mut arrow = Element::arrow(
            &[Vec2::ZERO, Vec2::new(100.0, 0.0)],
            Style {
                arrow_end: Arrowhead::Triangle,
                ..Style::default()
            },
        );
        arrow.rotation = 0.5;
        doc.add(arrow);
        let svg = to_svg(&doc, &SvgOptions::default());
        assert!(svg.contains("rotate("));
        assert!(svg.contains("<polygon"));
    }
}
