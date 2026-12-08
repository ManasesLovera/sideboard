//! Core, UI-independent model for Sideboard.
//!
//! Nothing in this crate depends on `egui`. The desktop application owns the
//! transient interaction state; this crate owns documents, geometry, cameras,
//! selections, history, hit testing, and the versioned file format.

pub mod camera;
pub mod color;
pub mod geometry;

pub use camera::Camera;
pub use color::Rgba;
pub use geometry::{Rect, Vec2};
