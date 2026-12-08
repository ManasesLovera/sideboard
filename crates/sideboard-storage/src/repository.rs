use crate::paths::default_data_dir;
use crate::workspace::{BoardMeta, WORKSPACE_FORMAT, WORKSPACE_VERSION, Workspace, WorkspaceFile};
use serde_json::Value;
use sideboard_core::document::now_unix;
use sideboard_core::element::{Element, Style, TextAlign};
use sideboard_core::serialization::{self, SerializationError};
use sideboard_core::{Document, Rgba, Vec2};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const WORKSPACE_FILE: &str = "workspace.json";
const BOARDS_DIR: &str = "boards";

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not parse workspace: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid workspace: {0}")]
    InvalidWorkspace(String),
    #[error("workspace version {found} is newer than this build (supports {supported})")]
    WorkspaceTooNew { found: u64, supported: u32 },
    #[error("document error: {0}")]
    Document(#[from] SerializationError),
    #[error("whiteboard {0} was not found")]
    BoardNotFound(Uuid),
    #[error("scope {0} was not found")]
    ScopeNotFound(Uuid),
}

pub struct Repository {
    root: PathBuf,
    workspace: Workspace,
    notice: Option<String>,
}

impl Repository {
    pub fn open_default() -> Result<Self, StorageError> {
        Self::open(default_data_dir())
    }

    pub fn open(root: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        fs::create_dir_all(root.join(BOARDS_DIR))?;
        let workspace_path = root.join(WORKSPACE_FILE);
        let existed = workspace_path.exists();
        let mut notice = None;

        let mut workspace = if existed {
            match load_workspace(&workspace_path) {
                Ok(workspace) => workspace,
                Err(StorageError::WorkspaceTooNew { found, supported }) => {
                    return Err(StorageError::WorkspaceTooNew { found, supported });
                }
                Err(error @ StorageError::Io(_)) => return Err(error),
                Err(error) => {
                    let backup = root.join(format!("workspace.corrupt-{}.json", now_unix()));
                    let _ = fs::rename(&workspace_path, &backup);
                    notice = Some(format!(
                        "The workspace index could not be read ({error}). It was moved to {} and a fresh workspace was created.",
                        backup.display()
                    ));
                    Workspace::default()
                }
            }
        } else {
            Workspace::default()
        };
        workspace.ensure_valid();

        let had_notice = notice.is_some();
        let mut repository = Self {
            root,
            workspace,
            notice,
        };
        if repository.workspace.board_count() == 0 && (!existed || had_notice) {
            repository.bootstrap_welcome()?;
        } else {
            repository.save_workspace()?;
        }
        Ok(repository)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    pub fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    pub fn workspace_mut(&mut self) -> &mut Workspace {
        &mut self.workspace
    }

    pub fn save_workspace(&self) -> Result<(), StorageError> {
        let file = WorkspaceFile {
            format: WORKSPACE_FORMAT.to_owned(),
            version: WORKSPACE_VERSION,
            workspace: self.workspace.clone(),
        };
        let json = serde_json::to_string_pretty(&file)?;
        write_atomic(&self.root.join(WORKSPACE_FILE), &json)?;
        Ok(())
    }

    pub fn board_path(&self, id: Uuid) -> PathBuf {
        self.root.join(BOARDS_DIR).join(format!("{id}.json"))
    }

    pub fn load_board(&self, id: Uuid) -> Result<Document, StorageError> {
        let path = self.board_path(id);
        if !path.exists() {
            return Err(StorageError::BoardNotFound(id));
        }
        let input = fs::read_to_string(path)?;
        Ok(serialization::from_json(&input)?)
    }

    pub fn save_board(&self, document: &Document) -> Result<(), StorageError> {
        let json = serialization::to_json_pretty(document)?;
        write_atomic(&self.board_path(document.id), &json)?;
        Ok(())
    }

    pub fn create_board(
        &mut self,
        scope_id: Uuid,
        name: impl Into<String>,
    ) -> Result<Document, StorageError> {
        if self.workspace.scope(scope_id).is_none() {
            return Err(StorageError::ScopeNotFound(scope_id));
        }
        let name = self.workspace.unique_board_name(scope_id, &name.into());
        let document = Document::new(name.clone());
        self.save_board(&document)?;
        let mut meta = BoardMeta::new(document.id, name);
        meta.element_count = document.elements.len();
        self.workspace.add_board(scope_id, meta);
        self.workspace.mark_opened(document.id);
        self.save_workspace()?;
        Ok(document)
    }

    /// Persist the open document and refresh its sidebar metadata.
    pub fn persist_session(
        &mut self,
        document: &Document,
        scope_id: Uuid,
    ) -> Result<(), StorageError> {
        self.save_board(document)?;
        if self.workspace.board(document.id).is_some() {
            self.workspace
                .touch_board(document.id, &document.name, document.elements.len());
        } else {
            let mut meta = BoardMeta::new(document.id, document.name.clone());
            meta.element_count = document.elements.len();
            self.workspace.add_board(scope_id, meta);
        }
        self.workspace.last_board = Some(document.id);
        self.save_workspace()?;
        Ok(())
    }

    pub fn duplicate_board(
        &mut self,
        source_id: Uuid,
        scope_id: Uuid,
    ) -> Result<Document, StorageError> {
        let source = self.load_board(source_id)?;
        if self.workspace.scope(scope_id).is_none() {
            return Err(StorageError::ScopeNotFound(scope_id));
        }
        let base = format!("{} copy", source.name);
        let name = self.workspace.unique_board_name(scope_id, &base);
        let copy = source.duplicated(name.clone());
        self.save_board(&copy)?;
        let mut meta = BoardMeta::new(copy.id, name);
        meta.element_count = copy.elements.len();
        self.workspace.add_board(scope_id, meta);
        self.workspace.mark_opened(copy.id);
        self.save_workspace()?;
        Ok(copy)
    }

    pub fn import_document(
        &mut self,
        mut document: Document,
        scope_id: Uuid,
    ) -> Result<Document, StorageError> {
        if self.workspace.scope(scope_id).is_none() {
            return Err(StorageError::ScopeNotFound(scope_id));
        }
        if self.workspace.board(document.id).is_some() || self.board_path(document.id).exists() {
            document.id = Uuid::new_v4();
        }
        let name = self.workspace.unique_board_name(scope_id, &document.name);
        document.name = name.clone();
        document.touch();
        self.save_board(&document)?;
        let mut meta = BoardMeta::new(document.id, name);
        meta.element_count = document.elements.len();
        self.workspace.add_board(scope_id, meta);
        self.workspace.mark_opened(document.id);
        self.save_workspace()?;
        Ok(document)
    }

    pub fn delete_board(&mut self, id: Uuid) -> Result<bool, StorageError> {
        let path = self.board_path(id);
        if path.exists() {
            fs::remove_file(path)?;
        }
        let removed = self.workspace.remove_board(id).is_some();
        if removed {
            self.save_workspace()?;
        }
        Ok(removed)
    }

    pub fn import_json(&self, path: &Path) -> Result<Document, StorageError> {
        let input = fs::read_to_string(path)?;
        Ok(serialization::from_json(&input)?)
    }

    pub fn export_json(&self, document: &Document, path: &Path) -> Result<(), StorageError> {
        let json = serialization::to_json_pretty(document)?;
        write_atomic(path, &json)?;
        Ok(())
    }

    fn bootstrap_welcome(&mut self) -> Result<(), StorageError> {
        let scope_id = self
            .workspace
            .selected_scope
            .or_else(|| self.workspace.scopes.first().map(|scope| scope.id))
            .ok_or_else(|| StorageError::InvalidWorkspace("no scope available".to_owned()))?;
        let document = welcome_document();
        self.save_board(&document)?;
        let mut meta = BoardMeta::new(document.id, document.name.clone());
        meta.element_count = document.elements.len();
        self.workspace.add_board(scope_id, meta);
        self.workspace.mark_opened(document.id);
        self.save_workspace()?;
        Ok(())
    }
}

fn load_workspace(path: &Path) -> Result<Workspace, StorageError> {
    let input = fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&input)?;
    let object = value
        .as_object()
        .ok_or_else(|| StorageError::InvalidWorkspace("expected a JSON object".to_owned()))?;
    let format = object
        .get("format")
        .and_then(|value| value.as_str())
        .ok_or_else(|| StorageError::InvalidWorkspace("missing format".to_owned()))?;
    if format != WORKSPACE_FORMAT {
        return Err(StorageError::InvalidWorkspace(format!(
            "unexpected format `{format}`"
        )));
    }
    let version = object
        .get("version")
        .and_then(|value| value.as_u64())
        .ok_or_else(|| StorageError::InvalidWorkspace("missing version".to_owned()))?;
    if version > u64::from(WORKSPACE_VERSION) {
        return Err(StorageError::WorkspaceTooNew {
            found: version,
            supported: WORKSPACE_VERSION,
        });
    }
    if version == 0 {
        return Err(StorageError::InvalidWorkspace(
            "invalid workspace version 0".to_owned(),
        ));
    }
    let file: WorkspaceFile = serde_json::from_value(value)?;
    Ok(file.workspace)
}

fn write_atomic(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "sideboard".to_owned());
    let temporary = path.with_file_name(format!(".{file_name}.tmp-{}", Uuid::new_v4()));
    fs::write(&temporary, contents)?;
    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

fn welcome_document() -> Document {
    let mut document = Document::new("Welcome to Sideboard");
    document.camera.position = Vec2::new(390.0, 180.0);
    document.camera.zoom = 1.0;

    let ink = Rgba::rgb(30, 30, 30);
    let muted = Rgba::rgb(107, 114, 128);

    let mut title_style = Style::text_default(40.0);
    title_style.stroke = ink;
    let title = text_element(
        Vec2::new(0.0, -40.0),
        "Welcome to Sideboard",
        40.0,
        560.0,
        title_style,
    );
    document.add(title);

    let mut subtitle_style = Style::text_default(16.0);
    subtitle_style.stroke = muted;
    document.add(text_element(
        Vec2::new(2.0, 22.0),
        "A local-first infinite canvas. Everything autosaves.",
        16.0,
        560.0,
        subtitle_style,
    ));

    let blue = Style {
        background: Rgba::rgb(165, 216, 255),
        corner_radius: 18.0,
        stroke: ink,
        ..Style::default()
    };
    document.add(Element::rectangle(
        Vec2::new(0.0, 90.0),
        Vec2::new(300.0, 150.0),
        blue,
    ));

    let mut list_style = Style::text_default(18.0);
    list_style.stroke = ink;
    document.add(text_element(
        Vec2::new(24.0, 112.0),
        "Draw shapes\nSelect and move\nPan and zoom\nUndo and redo",
        18.0,
        250.0,
        list_style,
    ));

    let yellow = Style {
        background: Rgba::rgb(255, 236, 153),
        corner_radius: 12.0,
        stroke: ink,
        ..Style::default()
    };
    document.add(Element::ellipse(
        Vec2::new(350.0, 95.0),
        Vec2::new(170.0, 140.0),
        yellow,
    ));

    let mut center_style = Style::text_default(18.0);
    center_style.stroke = ink;
    center_style.text_align = TextAlign::Center;
    document.add(text_element(
        Vec2::new(360.0, 145.0),
        "Ellipse",
        18.0,
        150.0,
        center_style.clone(),
    ));

    let green = Style {
        background: Rgba::rgb(178, 242, 187),
        corner_radius: 12.0,
        stroke: ink,
        ..Style::default()
    };
    document.add(Element::diamond(
        Vec2::new(570.0, 95.0),
        Vec2::new(170.0, 140.0),
        green,
    ));
    document.add(text_element(
        Vec2::new(580.0, 145.0),
        "Diamond",
        18.0,
        150.0,
        center_style,
    ));

    let mut arrow_style = Style {
        stroke: Rgba::rgb(30, 64, 175),
        stroke_width: 2.5,
        arrow_end: sideboard_core::Arrowhead::Triangle,
        ..Style::default()
    };
    arrow_style.fill = sideboard_core::FillStyle::None;
    document.add(Element::arrow(
        &[Vec2::new(305.0, 165.0), Vec2::new(342.0, 165.0)],
        arrow_style.clone(),
    ));
    document.add(Element::arrow(
        &[Vec2::new(526.0, 165.0), Vec2::new(562.0, 165.0)],
        arrow_style,
    ));

    let mut squiggle = Style::default();
    squiggle.stroke = Rgba::rgb(224, 49, 49);
    squiggle.stroke_width = 3.0;
    squiggle.fill = sideboard_core::FillStyle::None;
    document.add(Element::freehand(
        &[
            Vec2::new(0.0, 292.0),
            Vec2::new(24.0, 316.0),
            Vec2::new(48.0, 288.0),
            Vec2::new(72.0, 316.0),
            Vec2::new(96.0, 290.0),
            Vec2::new(122.0, 314.0),
        ],
        squiggle,
    ));

    let mut hint_style = Style::text_default(14.0);
    hint_style.stroke = muted;
    document.add(text_element(
        Vec2::new(148.0, 292.0),
        "Try the toolbar: V, R, O, D, A, P. Ctrl+Z undoes.",
        14.0,
        500.0,
        hint_style,
    ));

    document
}

fn text_element(pos: Vec2, text: &str, font_size: f32, width: f32, style: Style) -> Element {
    let lines = text.lines().count().max(1) as f32;
    let mut element = Element::new_text(pos, text, font_size, style);
    element.w = width;
    element.h = (font_size * 1.3 * lines).max(font_size * 1.3);
    element
}

#[cfg(test)]
mod tests {
    use super::*;
    use sideboard_core::element::Element;
    use tempfile::tempdir;

    #[test]
    fn first_open_creates_welcome_board() {
        let dir = tempdir().unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        assert_eq!(repo.workspace().scopes.len(), 1);
        assert_eq!(repo.workspace().board_count(), 1);
        let id = repo.workspace().last_board.unwrap();
        let document = repo.load_board(id).unwrap();
        assert_eq!(document.name, "Welcome to Sideboard");
        assert!(!document.elements.is_empty());
        assert!(dir.path().join(WORKSPACE_FILE).exists());
    }

    #[test]
    fn boards_persist_across_reopen() {
        let dir = tempdir().unwrap();
        let mut repo = Repository::open(dir.path()).unwrap();
        let scope = repo.workspace().scopes[0].id;
        let mut document = repo.create_board(scope, "Architecture").unwrap();
        document.add(Element::rectangle(
            Vec2::new(10.0, 10.0),
            Vec2::new(100.0, 60.0),
            Style::default(),
        ));
        repo.persist_session(&document, scope).unwrap();

        let reopened = Repository::open(dir.path()).unwrap();
        let meta = reopened.workspace().board(document.id).unwrap();
        assert_eq!(meta.name, "Architecture");
        assert_eq!(meta.element_count, 1);
        let loaded = reopened.load_board(document.id).unwrap();
        assert_eq!(loaded.elements.len(), 1);
    }

    #[test]
    fn existing_empty_workspace_is_not_rebootstrapped() {
        let dir = tempdir().unwrap();
        let mut repo = Repository::open(dir.path()).unwrap();
        let id = repo.workspace().last_board.unwrap();
        assert!(repo.delete_board(id).unwrap());
        assert_eq!(repo.workspace().board_count(), 0);
        drop(repo);
        let reopened = Repository::open(dir.path()).unwrap();
        assert_eq!(reopened.workspace().board_count(), 0);
    }

    #[test]
    fn delete_board_removes_file_and_index_entry() {
        let dir = tempdir().unwrap();
        let mut repo = Repository::open(dir.path()).unwrap();
        let scope = repo.workspace().scopes[0].id;
        let document = repo.create_board(scope, "Scratch").unwrap();
        assert!(repo.board_path(document.id).exists());
        assert!(repo.delete_board(document.id).unwrap());
        assert!(!repo.board_path(document.id).exists());
        assert!(repo.workspace().board(document.id).is_none());
    }

    #[test]
    fn corrupt_workspace_is_backed_up() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join(WORKSPACE_FILE), "{ not json").unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        assert!(repo.notice().is_some());
        assert_eq!(repo.workspace().board_count(), 1);
        let backups: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("workspace.corrupt-")
            })
            .collect();
        assert_eq!(backups.len(), 1);
    }

    #[test]
    fn future_workspace_version_is_not_overwritten() {
        let dir = tempdir().unwrap();
        let repo = Repository::open(dir.path()).unwrap();
        drop(repo);
        let path = dir.path().join(WORKSPACE_FILE);
        let mut value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        value["version"] = serde_json::json!(99);
        let json = serde_json::to_string(&value).unwrap();
        fs::write(&path, &json).unwrap();
        assert!(matches!(
            Repository::open(dir.path()),
            Err(StorageError::WorkspaceTooNew { found: 99, .. })
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), json);
    }

    #[test]
    fn import_collision_gets_a_new_document_id() {
        let dir = tempdir().unwrap();
        let mut repo = Repository::open(dir.path()).unwrap();
        let scope = repo.workspace().scopes[0].id;
        let source = repo
            .load_board(repo.workspace().last_board.unwrap())
            .unwrap();
        let imported = repo.import_document(source.clone(), scope).unwrap();
        assert_ne!(imported.id, source.id);
        assert_eq!(imported.elements[0].id, source.elements[0].id);
        assert!(repo.workspace().board(imported.id).is_some());
    }
}
