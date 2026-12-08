//! Core, UI-independent model for Sideboard.
//!
//! Nothing in this crate depends on `egui`. The desktop application owns the
//! transient interaction state; this crate owns documents, geometry, cameras,
//! selections, history, hit testing, and the versioned file format.
