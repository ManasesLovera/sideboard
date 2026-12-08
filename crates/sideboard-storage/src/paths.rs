use std::path::PathBuf;

/// Resolve the application data directory. `SIDEBOARD_DATA_DIR` wins, then
/// `XDG_DATA_HOME`, then `~/.local/share/sideboard`.
pub fn default_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("SIDEBOARD_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir).join("sideboard");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("sideboard");
        }
    }
    std::env::temp_dir().join("sideboard")
}
