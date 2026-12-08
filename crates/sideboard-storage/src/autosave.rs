use std::time::{Duration, Instant};

/// Debounces writes after edits settle, avoiding a disk write per pointer move.
pub struct Autosave {
    interval: Duration,
    dirty_since: Option<Instant>,
}

impl Default for Autosave {
    fn default() -> Self {
        Self::new(700)
    }
}

impl Autosave {
    pub fn new(interval_ms: u64) -> Self {
        Self {
            interval: Duration::from_millis(interval_ms.clamp(100, 60_000)),
            dirty_since: None,
        }
    }

    pub fn mark_dirty(&mut self) {
        if self.dirty_since.is_none() {
            self.dirty_since = Some(Instant::now());
        }
    }

    pub fn mark_saved(&mut self) {
        self.dirty_since = None;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty_since.is_some()
    }

    pub fn due(&self) -> bool {
        self.dirty_since
            .is_some_and(|since| since.elapsed() >= self.interval)
    }

    pub fn interval(&self) -> Duration {
        self.interval
    }

    pub fn set_interval_ms(&mut self, interval_ms: u64) {
        self.interval = Duration::from_millis(interval_ms.clamp(100, 60_000));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn becomes_due_after_interval() {
        let mut autosave = Autosave::new(100);
        autosave.mark_dirty();
        assert!(autosave.is_dirty());
        std::thread::sleep(Duration::from_millis(120));
        assert!(autosave.due());
        autosave.mark_saved();
        assert!(!autosave.is_dirty());
        assert!(!autosave.due());
    }
}
