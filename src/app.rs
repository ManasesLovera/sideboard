use crate::ui;
use crate::ui::dialogs::Dialog;
use crate::ui::theme;
use eframe::CreationContext;
use egui::{Context, Key, KeyboardShortcut, Modifiers};
use sideboard_core::{Document, History, Selection};
use sideboard_renderer::TextureStore;
use sideboard_storage::{Autosave, Repository, ThemePreference};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub struct BoardSession {
    pub document: Document,
    pub history: History,
    pub selection: Selection,
    pub scope_id: Uuid,
    pub dirty: bool,
    pub last_saved: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub kind: ToastKind,
    pub message: String,
    pub created: Instant,
}

#[derive(Default)]
pub struct UiState {
    pub search: String,
    pub canvas_rect: Option<egui::Rect>,
    pub dialog: Dialog,
    pub show_settings: bool,
    pub show_about: bool,
    pub show_shortcuts: bool,
    pub toast: Option<Toast>,
}

pub struct SideboardApp {
    pub repo: Option<Repository>,
    pub startup_error: Option<String>,
    pub session: Option<BoardSession>,
    pub textures: TextureStore,
    pub ui: UiState,
    pub autosave: Autosave,
    pub show_dashboard: bool,
    pub applied_theme: Option<ThemePreference>,
    pub clipboard: Vec<sideboard_core::Element>,
}

impl SideboardApp {
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let (repo, startup_error) = match Repository::open_default() {
            Ok(repo) => (Some(repo), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let mut app = Self {
            repo,
            startup_error,
            session: None,
            textures: TextureStore::default(),
            ui: UiState::default(),
            autosave: Autosave::default(),
            show_dashboard: true,
            applied_theme: None,
            clipboard: Vec::new(),
        };
        let mut notice = None;
        if let Some(repo) = &mut app.repo {
            notice = repo.take_notice();
            app.autosave
                .set_interval_ms(repo.workspace().settings.autosave_ms);
        }
        if let Some(notice) = notice {
            app.toast(ToastKind::Info, notice);
        }
        app.apply_theme_if_needed(&cc.egui_ctx);
        if app.repo.is_some() {
            app.open_startup_board(&cc.egui_ctx);
        }
        app
    }

    pub fn preference(&self) -> ThemePreference {
        self.repo
            .as_ref()
            .map(|repo| repo.workspace().settings.theme)
            .unwrap_or_default()
    }

    pub fn dark(&self) -> bool {
        theme::is_dark(self.preference())
    }

    pub fn toast(&mut self, kind: ToastKind, message: impl Into<String>) {
        self.ui.toast = Some(Toast {
            kind,
            message: message.into(),
            created: Instant::now(),
        });
    }

    pub fn toast_error(&mut self, message: impl Into<String>) {
        self.toast(ToastKind::Error, message);
    }

    pub fn persist_workspace(&mut self) {
        let result = self
            .repo
            .as_ref()
            .map(|repo| repo.save_workspace())
            .transpose();
        match result {
            Ok(Some(())) => {}
            Ok(None) => {}
            Err(error) => self.toast_error(format!("Could not save workspace: {error}")),
        }
    }

    pub fn set_theme(&mut self, preference: ThemePreference) {
        if let Some(repo) = &mut self.repo {
            if repo.workspace().settings.theme == preference {
                return;
            }
            repo.workspace_mut().settings.theme = preference;
        }
        self.applied_theme = None;
        self.persist_workspace();
    }

    pub fn toggle_theme(&mut self) {
        let preference = match self.preference() {
            ThemePreference::Light => ThemePreference::Dark,
            ThemePreference::Dark => ThemePreference::Light,
        };
        self.set_theme(preference);
    }

    pub fn set_show_grid(&mut self, show: bool) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().settings.show_grid = show;
        }
        self.persist_workspace();
    }

    pub fn set_snap_to_grid(&mut self, snap: bool) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().settings.snap_to_grid = snap;
        }
        self.persist_workspace();
    }

    pub fn set_grid_size(&mut self, size: f32) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().settings.grid_size = size.clamp(4.0, 200.0);
        }
        self.persist_workspace();
    }

    pub fn set_autosave_ms(&mut self, millis: u64) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().settings.autosave_ms = millis;
        }
        self.autosave.set_interval_ms(millis);
        self.persist_workspace();
    }

    pub fn set_sidebar_collapsed(&mut self, collapsed: bool) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().settings.sidebar_collapsed = collapsed;
        }
        self.persist_workspace();
    }

    pub fn rename_workspace(&mut self, name: String) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return;
        }
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().name = trimmed.to_owned();
        }
    }

    pub fn default_scope_id(&self) -> Option<Uuid> {
        self.repo.as_ref().and_then(|repo| {
            repo.workspace()
                .selected_scope
                .or_else(|| repo.workspace().scopes.first().map(|scope| scope.id))
        })
    }

    pub fn scope_name(&self, id: Uuid) -> String {
        self.repo
            .as_ref()
            .and_then(|repo| repo.workspace().scope(id))
            .map(|scope| scope.name.clone())
            .unwrap_or_else(|| "Workspace".to_owned())
    }

    pub fn apply_theme_if_needed(&mut self, ctx: &Context) {
        let preference = self.preference();
        if self.applied_theme != Some(preference) {
            theme::apply(ctx, preference);
            self.applied_theme = Some(preference);
        }
    }

    fn open_startup_board(&mut self, ctx: &Context) {
        let target = self.repo.as_ref().and_then(|repo| {
            repo.workspace()
                .last_board
                .or_else(|| repo.workspace().all_boards().next().map(|board| board.id))
        });
        match target {
            Some(id) => {
                if !self.open_board(ctx, id) {
                    self.show_dashboard = true;
                }
            }
            None => self.show_dashboard = true,
        }
    }

    pub fn open_board(&mut self, ctx: &Context, id: Uuid) -> bool {
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.document.id == id)
        {
            self.show_dashboard = false;
            return true;
        }
        if !self.flush_current() {
            return false;
        }

        let (document, scope_id) = {
            let Some(repo) = &self.repo else {
                return false;
            };
            let document = match repo.load_board(id) {
                Ok(document) => document,
                Err(error) => {
                    self.toast_error(format!("Could not open whiteboard: {error}"));
                    return false;
                }
            };
            let scope_id = repo
                .workspace()
                .scope_of_board(id)
                .or(repo.workspace().selected_scope)
                .or_else(|| repo.workspace().scopes.first().map(|scope| scope.id));
            (document, scope_id)
        };
        let Some(scope_id) = scope_id else {
            self.toast_error("The workspace has no scope to open a whiteboard in.");
            return false;
        };

        self.textures.clear();
        let image_errors = self.textures.ensure_document_images(ctx, &document);
        if let Some((_, error)) = image_errors.into_iter().next() {
            self.toast_error(format!("An embedded image could not be loaded: {error}"));
        }

        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().mark_opened(id);
            if let Err(error) = repo.save_workspace() {
                tracing::warn!(%error, "could not persist opened board");
            }
        }

        self.session = Some(BoardSession {
            document,
            history: History::default(),
            selection: Selection::new(),
            scope_id,
            dirty: false,
            last_saved: Instant::now(),
        });
        self.autosave.mark_saved();
        self.show_dashboard = false;
        self.ui.dialog = Dialog::None;
        true
    }

    pub fn close_session(&mut self) {
        self.session = None;
        self.textures.clear();
        self.show_dashboard = true;
    }

    pub fn ensure_open_board(&mut self, ctx: &Context) {
        if self.session.is_some() {
            return;
        }
        let target = self.repo.as_ref().and_then(|repo| {
            repo.workspace()
                .last_board
                .or_else(|| repo.workspace().all_boards().next().map(|board| board.id))
        });
        if let Some(id) = target {
            self.open_board(ctx, id);
        } else {
            self.show_dashboard = true;
        }
    }

    pub fn flush_current(&mut self) -> bool {
        if self.session.as_ref().is_some_and(|session| session.dirty) {
            self.save_now()
        } else {
            true
        }
    }

    pub fn save_now(&mut self) -> bool {
        let result = {
            let Some(session) = self.session.as_mut() else {
                return true;
            };
            let Some(repo) = self.repo.as_mut() else {
                return false;
            };
            session.document.touch();
            repo.persist_session(&session.document, session.scope_id)
        };
        match result {
            Ok(()) => {
                if let Some(session) = self.session.as_mut() {
                    session.dirty = false;
                    session.last_saved = Instant::now();
                }
                self.autosave.mark_saved();
                true
            }
            Err(error) => {
                self.toast_error(format!("Could not save whiteboard: {error}"));
                false
            }
        }
    }

    pub fn mark_dirty(&mut self) {
        if let Some(session) = &mut self.session {
            session.dirty = true;
        }
        self.autosave.mark_dirty();
    }

    fn autosave_tick(&mut self, ctx: &Context) {
        if self.session.as_ref().is_some_and(|session| session.dirty) {
            ctx.request_repaint_after(Duration::from_millis(250));
            if self.autosave.due() {
                self.save_now();
            }
        }
        if self.ui.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    pub fn handle_shortcuts(&mut self, ctx: &Context) {
        let command_s = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
        if ctx.input_mut(|input| input.consume_shortcut(&command_s)) {
            self.save_now();
        }

        let escape = ctx.input(|input| input.key_pressed(Key::Escape));
        if escape {
            if !matches!(self.ui.dialog, Dialog::None) {
                self.ui.dialog = Dialog::None;
            } else if self.ui.show_settings {
                self.ui.show_settings = false;
            } else if self.ui.show_about {
                self.ui.show_about = false;
            } else if self.ui.show_shortcuts {
                self.ui.show_shortcuts = false;
            }
        }
    }

    pub fn retry_startup(&mut self, ctx: &Context) {
        match Repository::open_default() {
            Ok(mut repo) => {
                if let Some(notice) = repo.take_notice() {
                    self.toast(ToastKind::Info, notice);
                }
                self.autosave
                    .set_interval_ms(repo.workspace().settings.autosave_ms);
                self.repo = Some(repo);
                self.startup_error = None;
                self.applied_theme = None;
                self.apply_theme_if_needed(ctx);
                self.open_startup_board(ctx);
            }
            Err(error) => {
                self.startup_error = Some(error.to_string());
            }
        }
    }

    pub fn create_scope(&mut self, name: String) -> Option<Uuid> {
        let id = {
            let repo = self.repo.as_mut()?;
            let id = repo.workspace_mut().add_scope(name.trim());
            if let Err(error) = repo.save_workspace() {
                tracing::warn!(%error, "could not save new scope");
            }
            id
        };
        self.ui.dialog = Dialog::None;
        Some(id)
    }

    pub fn rename_scope(&mut self, id: Uuid, name: String) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().rename_scope(id, name);
            if let Err(error) = repo.save_workspace() {
                self.toast_error(format!("Could not rename scope: {error}"));
            }
        }
        self.ui.dialog = Dialog::None;
    }

    pub fn delete_scope(&mut self, ctx: &Context, id: Uuid) {
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.scope_id == id)
        {
            self.close_session();
        }
        if let Some(repo) = &mut self.repo {
            let board_ids = repo.workspace_mut().delete_scope(id);
            for board_id in board_ids {
                if let Err(error) = repo.delete_board(board_id) {
                    tracing::warn!(%error, "could not delete board file");
                }
            }
            if let Err(error) = repo.save_workspace() {
                self.toast_error(format!("Could not save workspace: {error}"));
            }
        }
        self.ui.dialog = Dialog::None;
        self.ensure_open_board(ctx);
    }

    pub fn move_scope(&mut self, id: Uuid, delta: isize) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().move_scope(id, delta);
            let _ = repo.save_workspace();
        }
    }

    pub fn toggle_scope_collapsed(&mut self, id: Uuid) {
        if let Some(repo) = &mut self.repo {
            if let Some(scope) = repo.workspace_mut().scope_mut(id) {
                scope.collapsed = !scope.collapsed;
            }
            let _ = repo.save_workspace();
        }
    }

    pub fn select_scope(&mut self, id: Uuid) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().selected_scope = Some(id);
            if let Some(scope) = repo.workspace_mut().scope_mut(id) {
                scope.collapsed = false;
            }
            let _ = repo.save_workspace();
        }
    }

    pub fn create_board(&mut self, ctx: &Context, scope_id: Uuid, name: String) {
        if !self.flush_current() {
            return;
        }
        let created = self
            .repo
            .as_mut()
            .map(|repo| repo.create_board(scope_id, name));
        match created {
            Some(Ok(document)) => {
                self.ui.dialog = Dialog::None;
                self.open_board(ctx, document.id);
            }
            Some(Err(error)) => self.toast_error(format!("Could not create whiteboard: {error}")),
            None => {}
        }
    }

    pub fn rename_board(&mut self, id: Uuid, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.document.id == id)
        {
            if let Some(session) = &mut self.session {
                session.document.rename(name);
            }
            self.mark_dirty();
            self.save_now();
        } else if let Some(repo) = &mut self.repo {
            let mut failure = None;
            match repo.load_board(id) {
                Ok(mut document) => {
                    document.rename(name.clone());
                    if let Err(error) = repo.save_board(&document) {
                        failure = Some(format!("Could not save whiteboard: {error}"));
                    }
                    repo.workspace_mut().rename_board(id, name);
                    let _ = repo.save_workspace();
                }
                Err(error) => failure = Some(format!("Could not rename whiteboard: {error}")),
            }
            if let Some(message) = failure {
                self.toast_error(message);
            }
        }
        self.ui.dialog = Dialog::None;
    }

    pub fn duplicate_board(&mut self, ctx: &Context, id: Uuid) {
        if !self.flush_current() {
            return;
        }
        let scope_id = self.repo.as_ref().and_then(|repo| {
            repo.workspace()
                .scope_of_board(id)
                .or(repo.workspace().selected_scope)
        });
        let Some(scope_id) = scope_id else {
            return;
        };
        let result = self
            .repo
            .as_mut()
            .map(|repo| repo.duplicate_board(id, scope_id));
        match result {
            Some(Ok(document)) => {
                self.open_board(ctx, document.id);
            }
            Some(Err(error)) => {
                self.toast_error(format!("Could not duplicate whiteboard: {error}"))
            }
            None => {}
        }
        self.ui.dialog = Dialog::None;
    }

    pub fn delete_board(&mut self, ctx: &Context, id: Uuid) {
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.document.id == id)
        {
            self.close_session();
        }
        if let Some(repo) = &mut self.repo {
            if let Err(error) = repo.delete_board(id) {
                self.toast_error(format!("Could not delete whiteboard: {error}"));
            }
        }
        self.ui.dialog = Dialog::None;
        self.ensure_open_board(ctx);
    }

    pub fn move_board(&mut self, id: Uuid, target_scope: Uuid) {
        if let Some(repo) = &mut self.repo {
            repo.workspace_mut().move_board(id, target_scope);
            let _ = repo.save_workspace();
        }
        if let Some(session) = &mut self.session {
            if session.document.id == id {
                session.scope_id = target_scope;
            }
        }
        self.ui.dialog = Dialog::None;
    }

    pub fn relative_time(timestamp: i64) -> String {
        let now = sideboard_core::document::now_unix();
        let delta = (now - timestamp).max(0);
        if delta < 60 {
            "just now".to_owned()
        } else if delta < 3_600 {
            format!("{} min ago", delta / 60)
        } else if delta < 86_400 {
            format!("{} h ago", delta / 3_600)
        } else if delta < 172_800 {
            "yesterday".to_owned()
        } else {
            format!("{} days ago", delta / 86_400)
        }
    }
}

impl eframe::App for SideboardApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.apply_theme_if_needed(ctx);
        if let Some(error) = self.startup_error.clone() {
            ui::startup::show(ctx, self, &error);
            return;
        }
        self.handle_shortcuts(ctx);
        ui::sidebar::show(ctx, self);
        ui::header::show(ctx, self);
        ui::main::show(ctx, self);
        ui::dialogs::show(ctx, self);
        ui::windows::show(ctx, self);
        ui::toast::show(ctx, self);
        self.autosave_tick(ctx);
    }
}

impl Drop for SideboardApp {
    fn drop(&mut self) {
        if let (Some(repo), Some(session)) = (&mut self.repo, &mut self.session) {
            if session.dirty {
                session.document.touch();
                let _ = repo.persist_session(&session.document, session.scope_id);
            }
            let _ = repo.save_workspace();
        }
    }
}
