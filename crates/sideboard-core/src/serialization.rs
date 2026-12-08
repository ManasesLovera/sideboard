use crate::camera::MIN_ZOOM;
use crate::document::Document;
use crate::element::MIN_ELEMENT_SIZE;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

pub const FORMAT: &str = "sideboard";
pub const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct DocumentFile {
    format: String,
    version: u32,
    #[serde(flatten)]
    document: Document,
}

#[derive(Debug, thiserror::Error)]
pub enum SerializationError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("this file is not a Sideboard document")]
    MissingFormat,
    #[error("unsupported document format `{0}`")]
    UnsupportedFormat(String),
    #[error("missing or invalid document version")]
    MissingVersion,
    #[error("document version {found} is newer than this build (supports {supported})")]
    UnsupportedVersion { found: u64, supported: u32 },
    #[error("invalid document: {0}")]
    Invalid(String),
}

pub fn to_json(document: &Document) -> Result<String, SerializationError> {
    validate(document)?;
    let file = DocumentFile {
        format: FORMAT.to_owned(),
        version: CURRENT_VERSION,
        document: document.clone(),
    };
    Ok(serde_json::to_string(&file)?)
}

pub fn to_json_pretty(document: &Document) -> Result<String, SerializationError> {
    validate(document)?;
    let file = DocumentFile {
        format: FORMAT.to_owned(),
        version: CURRENT_VERSION,
        document: document.clone(),
    };
    Ok(serde_json::to_string_pretty(&file)?)
}

pub fn from_json(input: &str) -> Result<Document, SerializationError> {
    let value: serde_json::Value = serde_json::from_str(input)?;
    let object = value.as_object().ok_or(SerializationError::MissingFormat)?;

    let format = object
        .get("format")
        .and_then(|value| value.as_str())
        .ok_or(SerializationError::MissingFormat)?;
    if format != FORMAT {
        return Err(SerializationError::UnsupportedFormat(format.to_owned()));
    }

    let version = object
        .get("version")
        .and_then(|value| value.as_u64())
        .ok_or(SerializationError::MissingVersion)?;
    if version > u64::from(CURRENT_VERSION) {
        return Err(SerializationError::UnsupportedVersion {
            found: version,
            supported: CURRENT_VERSION,
        });
    }
    if version == 0 {
        return Err(SerializationError::MissingVersion);
    }

    let mut file: DocumentFile = serde_json::from_value(value)?;
    sanitize(&mut file.document);
    validate(&file.document)?;
    Ok(file.document)
}

/// Repair harmless out-of-range values that can appear in hand-edited files.
pub fn sanitize(document: &mut Document) {
    document.camera.zoom = if document.camera.zoom.is_finite() {
        document
            .camera
            .zoom
            .clamp(MIN_ZOOM, crate::camera::MAX_ZOOM)
    } else {
        1.0
    };
    if !document.camera.position.is_finite() {
        document.camera.position = crate::geometry::Vec2::ZERO;
    }
    for element in &mut document.elements {
        if !element.w.is_finite() || element.w <= 0.0 {
            element.w = MIN_ELEMENT_SIZE;
        }
        if !element.h.is_finite() || element.h <= 0.0 {
            element.h = MIN_ELEMENT_SIZE;
        }
        if !element.rotation.is_finite() {
            element.rotation = 0.0;
        } else {
            element.rotation = crate::element::normalize_angle(element.rotation);
        }
        if !element.style.stroke_width.is_finite() {
            element.style.stroke_width = 2.0;
        }
        element.style.stroke_width = element.style.stroke_width.clamp(0.0, 80.0);
        if !element.style.opacity.is_finite() {
            element.style.opacity = 1.0;
        }
        element.style.opacity = element.style.opacity.clamp(0.0, 1.0);
        if !element.style.font_size.is_finite() || element.style.font_size <= 0.0 {
            element.style.font_size = 20.0;
        }
        element.style.font_size = element.style.font_size.clamp(1.0, 512.0);
        if !element.style.corner_radius.is_finite() || element.style.corner_radius < 0.0 {
            element.style.corner_radius = 0.0;
        }
    }
}

/// Structural validation shared by import and export.
pub fn validate(document: &Document) -> Result<(), SerializationError> {
    let mut ids = HashSet::with_capacity(document.elements.len());
    for element in &document.elements {
        if !ids.insert(element.id) {
            return Err(SerializationError::Invalid(format!(
                "duplicate element id {}",
                element.id
            )));
        }
        if !element.x.is_finite()
            || !element.y.is_finite()
            || !element.w.is_finite()
            || !element.h.is_finite()
            || !element.rotation.is_finite()
        {
            return Err(SerializationError::Invalid(format!(
                "element {} has non-finite geometry",
                element.id
            )));
        }
        if element.w <= 0.0 || element.h <= 0.0 {
            return Err(SerializationError::Invalid(format!(
                "element {} has a non-positive size",
                element.id
            )));
        }
    }
    if !document.camera.zoom.is_finite() || document.camera.zoom <= 0.0 {
        return Err(SerializationError::Invalid(
            "camera zoom must be a positive finite number".to_owned(),
        ));
    }
    if !document.camera.position.is_finite() {
        return Err(SerializationError::Invalid(
            "camera position must be finite".to_owned(),
        ));
    }
    Ok(())
}

/// Assign new document, element, and group identities while preserving the
/// document contents. Used when importing a document into the workspace.
pub fn reidentify_preserving_elements(document: &Document, name: impl Into<String>) -> Document {
    let mut copy = document.duplicated(name);
    copy.elements = document.elements.clone();
    copy
}

pub fn new_element_id() -> Uuid {
    Uuid::new_v4()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Element, Style};
    use crate::geometry::Vec2;

    fn sample() -> Document {
        let mut doc = Document::new("Sample");
        doc.add(Element::rectangle(
            Vec2::new(10.0, 20.0),
            Vec2::new(100.0, 50.0),
            Style::default(),
        ));
        doc.add(Element::new_text(
            Vec2::new(30.0, 40.0),
            "Hello <Sideboard>",
            24.0,
            Style::text_default(24.0),
        ));
        doc.add(Element::arrow(
            &[Vec2::ZERO, Vec2::new(100.0, 100.0)],
            Style::default(),
        ));
        doc.add(Element::mermaid(
            Vec2::ZERO,
            Vec2::new(300.0, 200.0),
            "flowchart LR\nA --> B",
            Style::default(),
        ));
        doc.add(Element::image(
            Vec2::new(200.0, 200.0),
            Vec2::new(64.0, 64.0),
            "image/png",
            "aGVsbG8=",
            "pixel.png",
            Style::default(),
        ));
        doc
    }

    #[test]
    fn round_trips_every_element_type() {
        let doc = sample();
        let json = to_json_pretty(&doc).unwrap();
        assert!(json.contains("\"format\": \"sideboard\""));
        assert!(json.contains("\"version\": 1"));
        let restored = from_json(&json).unwrap();
        assert_eq!(restored, doc);
    }

    #[test]
    fn rejects_malformed_and_wrong_format() {
        assert!(matches!(
            from_json("{not json"),
            Err(SerializationError::Json(_))
        ));
        let wrong = r#"{"format":"excalidraw","version":1,"id":"00000000-0000-0000-0000-000000000000","name":"x"}"#;
        assert!(matches!(
            from_json(wrong),
            Err(SerializationError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn rejects_future_versions() {
        let doc = sample();
        let mut value: serde_json::Value = serde_json::from_str(&to_json(&doc).unwrap()).unwrap();
        value["version"] = serde_json::json!(99);
        let json = serde_json::to_string(&value).unwrap();
        match from_json(&json) {
            Err(SerializationError::UnsupportedVersion { found, supported }) => {
                assert_eq!(found, 99);
                assert_eq!(supported, CURRENT_VERSION);
            }
            other => panic!("expected unsupported version, got {other:?}"),
        }
    }

    #[test]
    fn rejects_duplicate_element_ids() {
        let mut doc = Document::new("dupes");
        let mut a = Element::rectangle(Vec2::ZERO, Vec2::new(10.0, 10.0), Style::default());
        let b = a.clone();
        a.id = Uuid::new_v4();
        let mut c = b.clone();
        c.id = a.id;
        doc.elements.push(a);
        doc.elements.push(c);
        assert!(matches!(
            validate(&doc),
            Err(SerializationError::Invalid(_))
        ));
    }

    #[test]
    fn sanitizes_non_positive_sizes_on_import() {
        let doc = Document::new("tiny");
        let mut json_value: serde_json::Value =
            serde_json::from_str(&to_json(&doc).unwrap()).unwrap();
        json_value["elements"] = serde_json::json!([{
            "id": Uuid::new_v4().to_string(),
            "x": 0.0,
            "y": 0.0,
            "w": -5.0,
            "h": 0.0,
            "kind": {"type": "rectangle"}
        }]);
        let restored = from_json(&serde_json::to_string(&json_value).unwrap()).unwrap();
        assert_eq!(restored.elements[0].w, MIN_ELEMENT_SIZE);
        assert_eq!(restored.elements[0].h, MIN_ELEMENT_SIZE);
    }

    #[test]
    fn edits_with_bad_geometry_are_rejected_on_export() {
        let mut doc = Document::new("bad");
        let mut element = Element::rectangle(Vec2::ZERO, Vec2::new(10.0, 10.0), Style::default());
        element.x = f32::NAN;
        doc.elements.push(element);
        assert!(to_json(&doc).is_err());
    }
}
