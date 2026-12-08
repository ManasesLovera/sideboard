//! Local persistence for Sideboard workspaces.

pub mod autosave;
pub mod paths;
pub mod repository;
pub mod workspace;

pub use autosave::Autosave;
pub use paths::default_data_dir;
pub use repository::{Repository, StorageError};
pub use workspace::{AppSettings, BoardMeta, Scope, ThemePreference, Workspace, WorkspaceFile};
