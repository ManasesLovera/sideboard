//! Core, UI-independent model for Sideboard.
//!
//! Nothing in this crate depends on `egui`. The desktop application owns the
//! transient interaction state; this crate owns documents, geometry, cameras,
//! selections, history, hit testing, and the versioned file format.

pub mod camera;
pub mod color;
pub mod document;
pub mod element;
pub mod geometry;
pub mod hit_testing;
pub mod selection;

pub use camera::Camera;
pub use color::Rgba;
pub use document::{Document, Metadata};
pub use element::{
    Arrowhead, Element, ElementKind, FillStyle, FontFamily, FontWeight, LineStyle, Style, TextAlign,
};
pub use geometry::{Rect, Vec2};
pub use selection::{Handle, Selection, SelectionFrame};
