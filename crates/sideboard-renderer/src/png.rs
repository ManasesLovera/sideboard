use sideboard_core::{Document, SvgOptions, svg};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("could not build SVG: {0}")]
    Svg(String),
    #[error("could not rasterize PNG: {0}")]
    Raster(String),
    #[error("could not write PNG: {0}")]
    Io(String),
}

pub fn export_png(
    document: &Document,
    options: &SvgOptions,
    path: &Path,
) -> Result<(), ExportError> {
    let bytes = export_png_bytes(document, options)?;
    std::fs::write(path, bytes).map_err(|error| ExportError::Io(error.to_string()))
}

pub fn export_png_bytes(document: &Document, options: &SvgOptions) -> Result<Vec<u8>, ExportError> {
    let svg = svg::to_svg(document, options);
    let mut usvg_options = resvg::usvg::Options::default();
    usvg_options.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_str(&svg, &usvg_options)
        .map_err(|error| ExportError::Svg(error.to_string()))?;

    let size = tree.size();
    let width = (size.width().ceil() as u32).max(1);
    let height = (size.height().ceil() as u32).max(1);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| ExportError::Raster("invalid output dimensions".to_owned()))?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|error| ExportError::Raster(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sideboard_core::{Element, Style, Vec2};

    #[test]
    fn rasterizes_a_document_to_png() {
        let mut doc = Document::new("png");
        doc.add(Element::rectangle(
            Vec2::new(10.0, 10.0),
            Vec2::new(120.0, 80.0),
            Style::default(),
        ));
        let bytes = export_png_bytes(&doc, &SvgOptions::default()).unwrap();
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
    }
}
