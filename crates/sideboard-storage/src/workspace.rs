use serde::{Deserialize, Serialize};
use sideboard_core::document::now_unix;
use uuid::Uuid;

pub const WORKSPACE_FORMAT: &str = "sideboard-workspace";
pub const WORKSPACE_VERSION: u32 = 1;
const RECENT_LIMIT: usize = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    Light,
    Dark,
}

fn default_true() -> bool {
    true
}

fn default_grid_size() -> f32 {
    24.0
}

fn default_sidebar_width() -> f32 {
    268.0
}

fn default_autosave_ms() -> u64 {
    700
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub theme: ThemePreference,
    #[serde(default = "default_true")]
    pub show_grid: bool,
    #[serde(default = "default_grid_size")]
    pub grid_size: f32,
    #[serde(default)]
    pub snap_to_grid: bool,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    #[serde(default = "default_autosave_ms")]
    pub autosave_ms: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::Light,
            show_grid: true,
            grid_size: default_grid_size(),
            snap_to_grid: false,
            sidebar_collapsed: false,
            sidebar_width: default_sidebar_width(),
            autosave_ms: default_autosave_ms(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardMeta {
    pub id: Uuid,
    pub name: String,
    #[serde(default = "now_unix")]
    pub created_at: i64,
    #[serde(default = "now_unix")]
    pub updated_at: i64,
    #[serde(default)]
    pub element_count: usize,
}

impl BoardMeta {
    pub fn new(id: Uuid, name: impl Into<String>) -> Self {
        let now = now_unix();
        Self {
            id,
            name: name.into(),
            created_at: now,
            updated_at: now,
            element_count: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scope {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub boards: Vec<BoardMeta>,
}

impl Scope {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            collapsed: false,
            boards: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub name: String,
    #[serde(default)]
    pub scopes: Vec<Scope>,
    #[serde(default)]
    pub selected_scope: Option<Uuid>,
    #[serde(default)]
    pub last_board: Option<Uuid>,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub recent: Vec<Uuid>,
}

#[derive(Serialize, Deserialize)]
pub struct WorkspaceFile {
    pub format: String,
    pub version: u32,
    #[serde(flatten)]
    pub workspace: Workspace,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new("My Workspace")
    }
}

impl Workspace {
    pub fn new(name: impl Into<String>) -> Self {
        let scope = Scope::new("Personal");
        Self {
            name: name.into(),
            selected_scope: Some(scope.id),
            scopes: vec![scope],
            last_board: None,
            settings: AppSettings::default(),
            recent: Vec::new(),
        }
    }

    pub fn ensure_valid(&mut self) -> bool {
        let mut changed = false;
        if self.name.trim().is_empty() {
            self.name = "My Workspace".to_owned();
            changed = true;
        }
        if self.scopes.is_empty() {
            let scope = Scope::new("Personal");
            self.selected_scope = Some(scope.id);
            self.scopes.push(scope);
            changed = true;
        }
        if self
            .selected_scope
            .is_none_or(|id| !self.scopes.iter().any(|scope| scope.id == id))
        {
            self.selected_scope = self.scopes.first().map(|scope| scope.id);
            changed = true;
        }
        self.recent.retain(|id| {
            self.scopes
                .iter()
                .any(|scope| scope.boards.iter().any(|b| b.id == *id))
        });
        if self.recent.len() > RECENT_LIMIT {
            self.recent.truncate(RECENT_LIMIT);
            changed = true;
        }
        changed
    }

    pub fn scope(&self, id: Uuid) -> Option<&Scope> {
        self.scopes.iter().find(|scope| scope.id == id)
    }

    pub fn scope_mut(&mut self, id: Uuid) -> Option<&mut Scope> {
        self.scopes.iter_mut().find(|scope| scope.id == id)
    }

    pub fn board(&self, id: Uuid) -> Option<&BoardMeta> {
        self.scopes
            .iter()
            .flat_map(|scope| scope.boards.iter())
            .find(|board| board.id == id)
    }

    pub fn board_mut(&mut self, id: Uuid) -> Option<&mut BoardMeta> {
        self.scopes
            .iter_mut()
            .flat_map(|scope| scope.boards.iter_mut())
            .find(|board| board.id == id)
    }

    pub fn scope_of_board(&self, id: Uuid) -> Option<Uuid> {
        self.scopes
            .iter()
            .find(|scope| scope.boards.iter().any(|board| board.id == id))
            .map(|scope| scope.id)
    }

    pub fn all_boards(&self) -> impl Iterator<Item = &BoardMeta> {
        self.scopes.iter().flat_map(|scope| scope.boards.iter())
    }

    pub fn board_count(&self) -> usize {
        self.all_boards().count()
    }

    pub fn add_scope(&mut self, name: impl Into<String>) -> Uuid {
        let scope = Scope::new(name);
        let id = scope.id;
        self.scopes.push(scope);
        self.selected_scope = Some(id);
        id
    }

    pub fn rename_scope(&mut self, id: Uuid, name: impl Into<String>) -> bool {
        let name = name.into();
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        if let Some(scope) = self.scope_mut(id) {
            scope.name = name.to_owned();
            true
        } else {
            false
        }
    }

    pub fn delete_scope(&mut self, id: Uuid) -> Vec<Uuid> {
        let Some(index) = self.scopes.iter().position(|scope| scope.id == id) else {
            return Vec::new();
        };
        let removed = self.scopes.remove(index);
        let board_ids: Vec<Uuid> = removed.boards.iter().map(|board| board.id).collect();
        self.recent.retain(|board| !board_ids.contains(board));
        if self
            .last_board
            .is_some_and(|board| board_ids.contains(&board))
        {
            self.last_board = None;
        }
        if self.scopes.is_empty() {
            let scope = Scope::new("Personal");
            self.selected_scope = Some(scope.id);
            self.scopes.push(scope);
        } else if self.selected_scope == Some(id) {
            self.selected_scope = self
                .scopes
                .get(index.saturating_sub(1))
                .or_else(|| self.scopes.first())
                .map(|scope| scope.id);
        }
        board_ids
    }

    pub fn move_scope(&mut self, id: Uuid, delta: isize) -> bool {
        let Some(index) = self.scopes.iter().position(|scope| scope.id == id) else {
            return false;
        };
        let target = (index as isize + delta).clamp(0, self.scopes.len() as isize - 1) as usize;
        if target == index {
            return false;
        }
        let scope = self.scopes.remove(index);
        self.scopes.insert(target, scope);
        true
    }

    pub fn add_board(&mut self, scope_id: Uuid, meta: BoardMeta) -> bool {
        let Some(scope) = self.scope_mut(scope_id) else {
            return false;
        };
        scope.boards.push(meta);
        true
    }

    pub fn remove_board(&mut self, id: Uuid) -> Option<BoardMeta> {
        for scope in &mut self.scopes {
            if let Some(index) = scope.boards.iter().position(|board| board.id == id) {
                let board = scope.boards.remove(index);
                self.recent.retain(|recent| *recent != id);
                if self.last_board == Some(id) {
                    self.last_board = None;
                }
                return Some(board);
            }
        }
        None
    }

    pub fn move_board(&mut self, id: Uuid, target_scope: Uuid) -> bool {
        if self.scope_of_board(id) == Some(target_scope) {
            return false;
        }
        let Some(board) = self.remove_board(id) else {
            return false;
        };
        if !self.add_board(target_scope, board) {
            return false;
        }
        true
    }

    pub fn rename_board(&mut self, id: Uuid, name: impl Into<String>) -> bool {
        let name = name.into();
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        if let Some(board) = self.board_mut(id) {
            board.name = name.to_owned();
            board.updated_at = now_unix();
            true
        } else {
            false
        }
    }

    pub fn touch_board(&mut self, id: Uuid, name: &str, element_count: usize) {
        if let Some(board) = self.board_mut(id) {
            board.name = name.to_owned();
            board.updated_at = now_unix();
            board.element_count = element_count;
        }
    }

    pub fn mark_opened(&mut self, id: Uuid) {
        self.last_board = Some(id);
        self.selected_scope = self.scope_of_board(id).or(self.selected_scope);
        self.recent.retain(|recent| *recent != id);
        self.recent.insert(0, id);
        self.recent.truncate(RECENT_LIMIT);
    }

    pub fn unique_board_name(&self, scope_id: Uuid, base: &str) -> String {
        let base = base.trim();
        let base = if base.is_empty() { "Untitled" } else { base };
        let existing: Vec<&str> = self
            .scope(scope_id)
            .map(|scope| {
                scope
                    .boards
                    .iter()
                    .map(|board| board.name.as_str())
                    .collect()
            })
            .unwrap_or_default();
        if !existing.contains(&base) {
            return base.to_owned();
        }
        for index in 2..10_000 {
            let candidate = format!("{base} {index}");
            if !existing.contains(&candidate.as_str()) {
                return candidate;
            }
        }
        format!("{base} {}", Uuid::new_v4())
    }

    pub fn recent_boards(&self, limit: usize) -> Vec<BoardMeta> {
        self.recent
            .iter()
            .filter_map(|id| self.board(*id).cloned())
            .take(limit)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_workspace_has_one_scope() {
        let workspace = Workspace::default();
        assert_eq!(workspace.scopes.len(), 1);
        assert_eq!(workspace.scopes[0].name, "Personal");
        assert_eq!(workspace.selected_scope, Some(workspace.scopes[0].id));
    }

    #[test]
    fn scope_and_board_lifecycle() {
        let mut workspace = Workspace::default();
        let engineering = workspace.add_scope("Engineering");
        let board = BoardMeta::new(Uuid::new_v4(), "Architecture");
        let id = board.id;
        assert!(workspace.add_board(engineering, board));
        assert_eq!(workspace.scope_of_board(id), Some(engineering));
        assert_eq!(
            workspace.unique_board_name(engineering, "Architecture"),
            "Architecture 2"
        );
        workspace.mark_opened(id);
        assert_eq!(workspace.recent.first(), Some(&id));
        assert!(workspace.move_board(id, workspace.scopes[0].id));
        assert!(workspace.remove_board(id).is_some());
    }

    #[test]
    fn deleting_the_last_scope_recreates_personal() {
        let mut workspace = Workspace::default();
        let id = workspace.scopes[0].id;
        workspace.delete_scope(id);
        assert_eq!(workspace.scopes.len(), 1);
        assert_eq!(workspace.scopes[0].name, "Personal");
    }

    #[test]
    fn scopes_reorder() {
        let mut workspace = Workspace::default();
        let a = workspace.add_scope("A");
        let b = workspace.add_scope("B");
        assert!(workspace.move_scope(b, -1));
        assert_eq!(workspace.scopes[2].id, a);
        assert_eq!(workspace.scopes[1].id, b);
    }

    #[test]
    fn invalid_settings_are_defaulted_on_deserialize() {
        let json = r#"{"name":"W","scopes":[]}"#;
        let workspace: Workspace = serde_json::from_str(json).unwrap();
        assert!(workspace.settings.show_grid);
        assert_eq!(workspace.settings.grid_size, 24.0);
    }
}
