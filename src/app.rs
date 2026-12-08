use crate::tools::{Interaction, Tool};
use crate::ui;
use crate::ui::dialogs::Dialog;
use crate::ui::theme;
use eframe::CreationContext;
use egui::{Context, Key, KeyboardShortcut, Modifiers};
use sideboard_core::{
    Arrowhead, Camera, Command, Document, Element, ElementKind, FillStyle, History, MergeKey, Rgba,
    Selection, Style, Vec2,
};
use sideboard_renderer::{TextureStore, encode_base64, image_info};
use sideboard_storage::{Autosave, Repository, ThemePreference};
use std::collections::{HashMap, HashSet};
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
pub enum AlignKind {
    Left,
    HorizontalCenter,
    Right,
    Top,
    VerticalCenter,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderAction {
    Forward,
    Backward,
    Front,
    Back,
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

#[derive(Clone)]
pub struct CanvasContextMenu {
    pub screen: egui::Pos2,
    pub world: Vec2,
    pub element: Option<Uuid>,
}

pub struct TextEditState {
    pub id: Uuid,
    pub buffer: String,
    pub before: Element,
    pub request_focus: bool,
    pub is_new: bool,
}

#[derive(Default)]
pub struct UiState {
    pub search: String,
    pub canvas_rect: Option<egui::Rect>,
    pub toolbar_width: f32,
    pub text_editor_rect: Option<egui::Rect>,
    pub context_menu: Option<CanvasContextMenu>,
    pub context_menu_rect: Option<egui::Rect>,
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
    pub clipboard: Vec<Element>,
    pub tool: Tool,
    pub interaction: Interaction,
    pub text_edit: Option<TextEditState>,
    board_histories: HashMap<Uuid, History>,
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
            tool: Tool::Select,
            interaction: Interaction::Idle,
            text_edit: None,
            board_histories: HashMap::new(),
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

        let history = if let Some(previous) = self.session.as_mut() {
            let previous_id = previous.document.id;
            let history = std::mem::take(&mut previous.history);
            self.board_histories.insert(previous_id, history);
            self.board_histories
                .remove(&document.id)
                .unwrap_or_default()
        } else {
            self.board_histories
                .remove(&document.id)
                .unwrap_or_default()
        };
        self.session = Some(BoardSession {
            document,
            history,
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
        if self.text_edit.is_some() {
            self.commit_text_edit();
        }
        if self.session.as_ref().is_some_and(|session| session.dirty) {
            self.save_now()
        } else {
            true
        }
    }

    pub fn save_now(&mut self) -> bool {
        if self.text_edit.is_some() {
            self.commit_text_edit();
        }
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
        if !self.interaction.is_idle() || self.text_edit.is_some() {
            ctx.request_repaint_after(Duration::from_millis(150));
            return;
        }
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
        let export_shortcut = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
        if ctx.input_mut(|input| input.consume_shortcut(&export_shortcut)) {
            self.export_json();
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
            } else if self.ui.context_menu.is_some() {
                self.ui.context_menu = None;
                self.ui.context_menu_rect = None;
            } else if self.text_edit.is_some() {
                self.cancel_text_edit();
            } else if !self.interaction.is_idle() {
                self.cancel_interaction();
            } else if self
                .session
                .as_ref()
                .is_some_and(|session| !session.selection.is_empty())
            {
                if let Some(session) = &mut self.session {
                    session.selection.clear();
                }
            } else {
                self.tool = Tool::Select;
            }
        }

        let modal = self.ui.dialog.is_open()
            || self.ui.show_settings
            || self.ui.show_about
            || self.ui.show_shortcuts
            || self.ui.context_menu.is_some();
        if modal || ctx.wants_keyboard_input() {
            return;
        }

        let modifiers = ctx.input(|input| input.modifiers);
        if !modifiers.command && !modifiers.alt {
            for key in [
                Key::V,
                Key::H,
                Key::R,
                Key::D,
                Key::O,
                Key::A,
                Key::L,
                Key::P,
                Key::T,
                Key::I,
                Key::E,
                Key::F,
            ] {
                if ctx.input(|input| input.key_pressed(key)) {
                    if let Some(tool) = Tool::from_key(key) {
                        if !tool.planned() {
                            self.tool = tool;
                        }
                    }
                }
            }
        }

        if ctx.input(|input| input.key_pressed(Key::Delete) || input.key_pressed(Key::Backspace)) {
            self.delete_selection();
        }

        let undo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
        let redo_shift = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
        let redo_y = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
        if ctx.input_mut(|input| input.consume_shortcut(&redo_shift)) {
            self.redo(ctx);
        } else if ctx.input_mut(|input| input.consume_shortcut(&undo)) {
            self.undo(ctx);
        } else if ctx.input_mut(|input| input.consume_shortcut(&redo_y)) {
            self.redo(ctx);
        }

        let copy = KeyboardShortcut::new(Modifiers::COMMAND, Key::C);
        let paste = KeyboardShortcut::new(Modifiers::COMMAND, Key::V);
        let duplicate = KeyboardShortcut::new(Modifiers::COMMAND, Key::D);
        let select_all = KeyboardShortcut::new(Modifiers::COMMAND, Key::A);
        if ctx.input_mut(|input| input.consume_shortcut(&copy)) {
            self.copy_selection();
        }
        if ctx.input_mut(|input| input.consume_shortcut(&paste)) {
            self.paste();
        }
        if ctx.input_mut(|input| input.consume_shortcut(&duplicate)) {
            self.duplicate_selection();
        }
        if ctx.input_mut(|input| input.consume_shortcut(&select_all)) {
            self.select_all();
        }
    }

    pub fn selected_elements(&self) -> Vec<Element> {
        let Some(session) = &self.session else {
            return Vec::new();
        };
        session
            .selection
            .iter()
            .filter_map(|id| session.document.find(*id).cloned())
            .collect()
    }

    pub fn selected_editable_elements(&self) -> Vec<Element> {
        self.selected_elements()
            .into_iter()
            .filter(|element| !element.locked)
            .collect()
    }

    pub fn add_elements(&mut self, elements: Vec<Element>, label: impl Into<String>) {
        if elements.is_empty() {
            return;
        }
        let Some(session) = &mut self.session else {
            return;
        };
        for element in &elements {
            session.document.add(element.clone());
        }
        session.history.record(
            Command::Add {
                elements: elements.clone(),
            },
            label,
            None,
        );
        session
            .selection
            .extend(elements.iter().map(|element| element.id));
        self.mark_dirty();
    }

    pub fn record_replace(
        &mut self,
        before: Vec<Element>,
        after: Vec<Element>,
        label: impl Into<String>,
        merge: Option<MergeKey>,
    ) {
        if before == after {
            return;
        }
        let Some(session) = &mut self.session else {
            return;
        };
        session
            .history
            .record(Command::Replace { before, after }, label, merge);
        self.mark_dirty();
    }

    pub fn undo(&mut self, ctx: &Context) {
        let Some(session) = &mut self.session else {
            return;
        };
        if session.history.undo(&mut session.document).is_none() {
            return;
        }
        self.after_history(ctx);
    }

    pub fn redo(&mut self, ctx: &Context) {
        let Some(session) = &mut self.session else {
            return;
        };
        if session.history.redo(&mut session.document).is_none() {
            return;
        }
        self.after_history(ctx);
    }

    fn after_history(&mut self, ctx: &Context) {
        self.interaction = Interaction::Idle;
        if let Some(session) = &mut self.session {
            session.selection.retain_existing(&session.document);
            self.textures.prune(&session.document);
        }
        let errors = {
            let Some(session) = &self.session else {
                return;
            };
            self.textures.ensure_document_images(ctx, &session.document)
        };
        if let Some((_, error)) = errors.into_iter().next() {
            self.toast_error(format!("An embedded image could not be loaded: {error}"));
        }
        self.mark_dirty();
    }

    pub fn delete_selection(&mut self) {
        let mut locked_only = false;
        let removed = {
            let Some(session) = &mut self.session else {
                return;
            };
            let ids: HashSet<Uuid> = session
                .selection
                .iter()
                .filter(|id| {
                    session
                        .document
                        .find(**id)
                        .is_some_and(|element| !element.locked)
                })
                .copied()
                .collect();
            if ids.is_empty() {
                locked_only = !session.selection.is_empty();
                Vec::new()
            } else {
                let removed = session.document.remove_ids(&ids);
                session.history.record(
                    Command::Remove {
                        entries: removed.clone(),
                    },
                    "delete",
                    None,
                );
                session.selection.retain_existing(&session.document);
                removed
            }
        };
        if removed.is_empty() {
            if locked_only {
                self.toast_error("Locked elements can't be deleted. Unlock them first.");
            }
            return;
        }
        self.mark_dirty();
    }

    pub fn copy_selection(&mut self) {
        let elements = self.selected_elements();
        if elements.is_empty() {
            return;
        }
        let count = elements.len();
        self.clipboard = elements;
        self.toast(
            ToastKind::Info,
            format!(
                "Copied {count} element{}",
                if count == 1 { "" } else { "s" }
            ),
        );
    }

    pub fn paste(&mut self) {
        if self.clipboard.is_empty() {
            return;
        }
        let mut group_map: HashMap<Uuid, Uuid> = HashMap::new();
        let mut pasted = Vec::with_capacity(self.clipboard.len());
        for element in &self.clipboard {
            let mut clone = element.clone();
            clone.id = Uuid::new_v4();
            clone.translate(Vec2::new(18.0, 18.0));
            if let Some(group) = element.group {
                clone.group = Some(*group_map.entry(group).or_insert_with(Uuid::new_v4));
            }
            pasted.push(clone);
        }
        if let Some(session) = &mut self.session {
            session.selection.clear();
        }
        self.add_elements(pasted, "paste");
    }

    pub fn duplicate_selection(&mut self) {
        let copies = {
            let Some(session) = &self.session else {
                return;
            };
            let ids: HashSet<Uuid> = session.selection.iter().copied().collect();
            if ids.is_empty() {
                return;
            }
            let copies = session
                .document
                .duplicate_elements(&ids, Vec2::new(18.0, 18.0));
            copies
        };
        if copies.is_empty() {
            return;
        }
        if let Some(session) = &mut self.session {
            session.selection.clear();
        }
        self.add_elements(copies, "duplicate");
    }

    pub fn select_all(&mut self) {
        if let Some(session) = &mut self.session {
            let ids = session.document.order_ids();
            session.selection.set(ids);
        }
    }

    pub fn lock_selection(&mut self, locked: bool) {
        let before = self.selected_elements();
        if before.is_empty() {
            return;
        }
        let after: Vec<Element> = before
            .iter()
            .cloned()
            .map(|mut element| {
                element.locked = locked;
                element
            })
            .collect();
        if let Some(session) = &mut self.session {
            for element in &after {
                session.document.replace(element.clone());
            }
        }
        self.record_replace(before, after, if locked { "lock" } else { "unlock" }, None);
    }

    pub fn group_selection(&mut self) {
        let before = self.selected_elements();
        if before.len() < 2 {
            self.toast(ToastKind::Info, "Select at least two elements to group.");
            return;
        }
        let ids: Vec<Uuid> = before.iter().map(|element| element.id).collect();
        let grouped = {
            let Some(session) = &mut self.session else {
                return;
            };
            session.document.group(&ids).is_some()
        };
        if !grouped {
            return;
        }
        let after = self.selected_elements();
        self.record_replace(before, after, "group", None);
    }

    pub fn ungroup_selection(&mut self) {
        let before = self.selected_elements();
        if before.is_empty() {
            return;
        }
        let ids: Vec<Uuid> = before.iter().map(|element| element.id).collect();
        let changed = {
            let Some(session) = &mut self.session else {
                return;
            };
            session.document.ungroup(&ids)
        };
        if !changed {
            return;
        }
        let after = self.selected_elements();
        self.record_replace(before, after, "ungroup", None);
    }

    pub fn reorder_selection(&mut self, action: OrderAction) {
        let (before, after, changed) = {
            let Some(session) = &mut self.session else {
                return;
            };
            if session.selection.is_empty() {
                return;
            }
            let ids: HashSet<Uuid> = session.selection.iter().copied().collect();
            let before = session.document.order_ids();
            let changed = match action {
                OrderAction::Forward => session.document.raise(&ids),
                OrderAction::Backward => session.document.lower(&ids),
                OrderAction::Front => session.document.bring_to_front(&ids),
                OrderAction::Back => session.document.send_to_back(&ids),
            };
            let after = session.document.order_ids();
            (before, after, changed)
        };
        if changed {
            if let Some(session) = &mut self.session {
                session
                    .history
                    .record(Command::Order { before, after }, "reorder", None);
            }
            self.mark_dirty();
        }
    }

    pub fn style_for_tool(&self, tool: Tool) -> Style {
        let dark = self.dark();
        let stroke = if dark {
            Rgba::rgb(0xe5, 0xe7, 0xeb)
        } else {
            Rgba::rgb(0x1e, 0x1e, 0x1e)
        };
        let background = if dark {
            Rgba::rgb(0x1e, 0x3a, 0x5f)
        } else {
            Rgba::rgb(0xa5, 0xd8, 0xff)
        };
        let mut style = Style {
            stroke,
            background,
            corner_radius: 12.0,
            ..Style::default()
        };
        match tool {
            Tool::Line => {
                style.fill = FillStyle::None;
                style.arrow_end = Arrowhead::None;
            }
            Tool::Arrow => {
                style.fill = FillStyle::None;
                style.arrow_end = Arrowhead::Triangle;
            }
            Tool::Freehand => {
                style.fill = FillStyle::None;
                style.stroke_width = 2.5;
            }
            Tool::Text => {
                style = Style::text_default(20.0);
                style.stroke = if dark {
                    Rgba::rgb(0xe5, 0xe7, 0xeb)
                } else {
                    Rgba::rgb(0x1e, 0x1e, 0x1e)
                };
            }
            Tool::Frame => {
                style.fill = FillStyle::None;
                style.background = Rgba::TRANSPARENT;
                style.stroke = if dark {
                    Rgba::rgb(0x9c, 0xa3, 0xaf)
                } else {
                    Rgba::rgb(0x6b, 0x72, 0x80)
                };
                style.stroke_width = 1.5;
                style.corner_radius = 8.0;
            }
            Tool::Image => {
                style.fill = FillStyle::None;
                style.background = Rgba::TRANSPARENT;
                style.stroke_width = 0.0;
            }
            _ => {}
        }
        style
    }

    pub fn create_text_at(&mut self, world: Vec2) {
        let style = self.style_for_tool(Tool::Text);
        let mut element = Element::new_text(world, "", 20.0, style);
        element.w = 240.0;
        element.h = 30.0;
        let id = element.id;
        self.add_elements(vec![element], "add text");
        self.tool = Tool::Select;
        self.start_new_text_edit(id);
    }

    pub fn insert_image_at(&mut self, ctx: &Context, world: Vec2) {
        self.tool = Tool::Select;
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
            .pick_file()
        else {
            return;
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.toast_error(format!("Could not read image: {error}"));
                return;
            }
        };
        let (pixel_width, pixel_height, mime) = match image_info(&bytes) {
            Ok(info) => info,
            Err(error) => {
                self.toast_error(error);
                return;
            }
        };
        let scale = (600.0 / pixel_width.max(pixel_height) as f32).min(1.0);
        let size = Vec2::new(
            (pixel_width as f32 * scale).max(32.0),
            (pixel_height as f32 * scale).max(32.0),
        );
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "image".to_owned());
        let style = self.style_for_tool(Tool::Image);
        let element = Element::image(
            world - size * 0.5,
            size,
            mime,
            encode_base64(&bytes),
            name,
            style,
        );
        if let Err(error) = self.textures.load_bytes(ctx, element.id, &bytes) {
            self.toast_error(error);
            return;
        }
        self.add_elements(vec![element], "insert image");
    }

    pub fn update_single_geometry(
        &mut self,
        id: Uuid,
        position: Option<Vec2>,
        size: Option<Vec2>,
        rotation: Option<f32>,
    ) {
        let Some(before) = self
            .session
            .as_ref()
            .and_then(|session| session.document.find(id).cloned())
        else {
            return;
        };
        let mut after = before.clone();
        if let Some(position) = position {
            after.set_pos(position);
        }
        if let Some(size) = size {
            let old = after.size();
            after.set_size(size);
            after.scale_points(old, after.size());
        }
        if let Some(rotation) = rotation {
            after.set_rotation(rotation);
        }
        if before == after {
            return;
        }
        if let Some(session) = &mut self.session {
            session.document.replace(after.clone());
        }
        self.record_replace(
            vec![before],
            vec![after],
            "geometry",
            Some(MergeKey {
                id,
                field: "geometry",
            }),
        );
    }

    pub fn update_selected_style(
        &mut self,
        label: &'static str,
        field: &'static str,
        update: impl Fn(&mut Style),
    ) {
        let before = self.selected_elements();
        if before.is_empty() {
            return;
        }
        let after: Vec<Element> = before
            .iter()
            .cloned()
            .map(|mut element| {
                update(&mut element.style);
                element
            })
            .collect();
        if before == after {
            return;
        }
        if let Some(session) = &mut self.session {
            for element in &after {
                session.document.replace(element.clone());
            }
        }
        let merge = before.first().map(|element| MergeKey {
            id: element.id,
            field,
        });
        self.record_replace(before, after, label, merge);
    }

    pub fn update_frame_name(&mut self, id: Uuid, name: String) {
        let Some(before) = self
            .session
            .as_ref()
            .and_then(|session| session.document.find(id).cloned())
        else {
            return;
        };
        let mut after = before.clone();
        if let ElementKind::Frame { name: frame_name } = &mut after.kind {
            *frame_name = name;
        } else {
            return;
        }
        if before == after {
            return;
        }
        if let Some(session) = &mut self.session {
            session.document.replace(after.clone());
        }
        self.record_replace(
            vec![before],
            vec![after],
            "frame name",
            Some(MergeKey {
                id,
                field: "frame-name",
            }),
        );
    }

    pub fn align_selection(&mut self, kind: AlignKind) {
        let before = self.selected_elements();
        if before.len() < 2 {
            return;
        }
        let Some(bounds) = before
            .iter()
            .map(|element| element.axis_aligned_bounds())
            .reduce(|a, b| a.union(b))
        else {
            return;
        };
        let after: Vec<Element> = before
            .iter()
            .cloned()
            .map(|mut element| {
                if element.locked {
                    return element;
                }
                let bounds_of_element = element.axis_aligned_bounds();
                let delta = match kind {
                    AlignKind::Left => Vec2::new(bounds.min.x - bounds_of_element.min.x, 0.0),
                    AlignKind::HorizontalCenter => {
                        Vec2::new(bounds.center().x - bounds_of_element.center().x, 0.0)
                    }
                    AlignKind::Right => Vec2::new(bounds.max.x - bounds_of_element.max.x, 0.0),
                    AlignKind::Top => Vec2::new(0.0, bounds.min.y - bounds_of_element.min.y),
                    AlignKind::VerticalCenter => {
                        Vec2::new(0.0, bounds.center().y - bounds_of_element.center().y)
                    }
                    AlignKind::Bottom => Vec2::new(0.0, bounds.max.y - bounds_of_element.max.y),
                };
                element.translate(delta);
                element
            })
            .collect();
        if before == after {
            return;
        }
        if let Some(session) = &mut self.session {
            for element in &after {
                session.document.replace(element.clone());
            }
        }
        self.record_replace(before, after, "align", None);
    }

    pub fn fit_camera_to_content(&mut self, viewport_size: Vec2) {
        let Some(session) = &mut self.session else {
            return;
        };
        match session.document.content_bounds() {
            Some(bounds) => {
                session.document.camera = Camera::fit(bounds, viewport_size, 80.0);
            }
            None => {
                session.document.camera = Camera::new(Vec2::ZERO, 1.0);
            }
        }
        self.mark_dirty();
    }

    pub fn start_text_edit(&mut self, id: Uuid) {
        let Some(element) = self
            .session
            .as_ref()
            .and_then(|session| session.document.find(id).cloned())
        else {
            return;
        };
        if !element.is_text() || element.locked {
            return;
        }
        let buffer = element.text().unwrap_or_default().to_owned();
        if let Some(session) = &mut self.session {
            session.selection.set([id]);
        }
        self.tool = Tool::Select;
        self.text_edit = Some(TextEditState {
            id,
            buffer,
            before: element,
            request_focus: true,
            is_new: false,
        });
    }

    pub fn start_new_text_edit(&mut self, id: Uuid) {
        let Some(element) = self
            .session
            .as_ref()
            .and_then(|session| session.document.find(id).cloned())
        else {
            return;
        };
        if let Some(session) = &mut self.session {
            session.selection.set([id]);
        }
        self.tool = Tool::Select;
        self.text_edit = Some(TextEditState {
            id,
            buffer: String::new(),
            before: element,
            request_focus: true,
            is_new: true,
        });
    }

    pub fn commit_text_edit(&mut self) {
        let Some(state) = self.text_edit.take() else {
            return;
        };
        let buffer = state.buffer.trim_end().to_owned();
        if buffer.trim().is_empty() {
            self.erase_ids(HashSet::from([state.id]));
            return;
        }
        let Some(mut after) = self
            .session
            .as_ref()
            .and_then(|session| session.document.find(state.id).cloned())
        else {
            return;
        };
        if after.text_mut().is_none() {
            return;
        }
        if let Some(text) = after.text_mut() {
            *text = buffer.clone();
        }
        let line_count = buffer.lines().count().max(1) as f32;
        after.h = (after.style.font_size * 1.3 * line_count).max(after.style.font_size * 1.3);
        if let Some(session) = &mut self.session {
            session.document.replace(after.clone());
        }
        self.record_replace(vec![state.before], vec![after], "edit text", None);
    }

    pub fn cancel_text_edit(&mut self) {
        let Some(state) = self.text_edit.take() else {
            return;
        };
        if state.is_new {
            self.erase_ids(HashSet::from([state.id]));
            return;
        }
        if let Some(session) = &mut self.session {
            session.document.replace(state.before);
        }
    }

    pub fn export_json(&mut self) {
        if self.text_edit.is_some() {
            self.commit_text_edit();
        }
        let Some(document) = self
            .session
            .as_ref()
            .map(|session| session.document.clone())
        else {
            return;
        };
        let file_name = format!("{}.sideboard.json", safe_file_stem(&document.name));
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Sideboard JSON", &["json"])
            .set_file_name(file_name)
            .save_file()
        else {
            return;
        };
        let result = self
            .repo
            .as_ref()
            .map(|repo| repo.export_json(&document, &path));
        match result {
            Some(Ok(())) => self.toast(ToastKind::Success, format!("Exported {}", path.display())),
            Some(Err(error)) => self.toast_error(format!("Could not export JSON: {error}")),
            None => {}
        }
    }

    pub fn export_png(&mut self) {
        if self.text_edit.is_some() {
            self.commit_text_edit();
        }
        let Some(document) = self
            .session
            .as_ref()
            .map(|session| session.document.clone())
        else {
            return;
        };
        let file_name = format!("{}.png", safe_file_stem(&document.name));
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG image", &["png"])
            .set_file_name(file_name)
            .save_file()
        else {
            return;
        };
        let max_world = document
            .content_bounds()
            .map(|bounds| bounds.width().max(bounds.height()))
            .unwrap_or(800.0);
        let scale = (6000.0 / (max_world + 128.0)).clamp(1.0, 2.0);
        let options = self.svg_options(scale);
        match sideboard_renderer::export_png(&document, &options, &path) {
            Ok(()) => self.toast(ToastKind::Success, format!("Exported {}", path.display())),
            Err(error) => self.toast_error(format!("Could not export PNG: {error}")),
        }
    }

    pub fn export_svg(&mut self) {
        if self.text_edit.is_some() {
            self.commit_text_edit();
        }
        let Some(document) = self
            .session
            .as_ref()
            .map(|session| session.document.clone())
        else {
            return;
        };
        let file_name = format!("{}.svg", safe_file_stem(&document.name));
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG image", &["svg"])
            .set_file_name(file_name)
            .save_file()
        else {
            return;
        };
        let options = self.svg_options(1.0);
        let svg = sideboard_core::svg::to_svg(&document, &options);
        match std::fs::write(&path, svg) {
            Ok(()) => self.toast(ToastKind::Success, format!("Exported {}", path.display())),
            Err(error) => self.toast_error(format!("Could not export SVG: {error}")),
        }
    }

    pub fn import_json(&mut self, ctx: &Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Sideboard JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let imported = self.repo.as_ref().map(|repo| repo.import_json(&path));
        let document = match imported {
            Some(Ok(document)) => document,
            Some(Err(error)) => {
                self.toast_error(format!("Could not import JSON: {error}"));
                return;
            }
            None => return,
        };
        let Some(scope_id) = self.default_scope_id() else {
            return;
        };
        let result = self
            .repo
            .as_mut()
            .map(|repo| repo.import_document(document, scope_id));
        match result {
            Some(Ok(document)) => {
                self.open_board(ctx, document.id);
                self.toast(ToastKind::Success, "Imported whiteboard");
            }
            Some(Err(error)) => self.toast_error(format!("Could not import whiteboard: {error}")),
            None => {}
        }
    }

    pub fn insert_image_dialog(&mut self, ctx: &Context) {
        let Some(camera) = self.session.as_ref().map(|session| session.document.camera) else {
            return;
        };
        self.insert_image_at(ctx, camera.position);
    }

    fn svg_options(&self, scale: f32) -> sideboard_core::SvgOptions {
        let background = if self.dark() {
            Rgba::rgb(0x15, 0x16, 0x1a)
        } else {
            Rgba::rgb(0xfb, 0xfb, 0xfa)
        };
        sideboard_core::SvgOptions {
            padding: 64.0,
            background: Some(background),
            scale,
        }
    }

    pub fn erase_ids(&mut self, ids: HashSet<Uuid>) {
        if ids.is_empty() {
            return;
        }
        let removed = {
            let Some(session) = &mut self.session else {
                return;
            };
            let removed = session.document.remove_ids(&ids);
            session.history.record(
                Command::Remove {
                    entries: removed.clone(),
                },
                "erase",
                None,
            );
            session.selection.retain_existing(&session.document);
            removed
        };
        if !removed.is_empty() {
            self.mark_dirty();
        }
    }

    pub fn cancel_interaction(&mut self) {
        let interaction = std::mem::take(&mut self.interaction);
        match interaction {
            Interaction::Move { originals, .. }
            | Interaction::Resize { originals, .. }
            | Interaction::Rotate { originals, .. } => {
                if let Some(session) = &mut self.session {
                    for element in originals {
                        session.document.replace(element);
                    }
                }
            }
            _ => {}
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
        let name = name.trim();
        if name.is_empty() {
            self.toast_error("Scope name cannot be empty.");
            return None;
        }
        let id = {
            let repo = self.repo.as_mut()?;
            let id = repo.workspace_mut().add_scope(name);
            if let Err(error) = repo.save_workspace() {
                tracing::warn!(%error, "could not save new scope");
            }
            id
        };
        self.ui.dialog = Dialog::None;
        Some(id)
    }

    pub fn rename_scope(&mut self, id: Uuid, name: String) {
        if name.trim().is_empty() {
            self.toast_error("Scope name cannot be empty.");
            return;
        }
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
            for board_id in &board_ids {
                self.board_histories.remove(board_id);
            }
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
        self.board_histories.remove(&id);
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
        if self.show_dashboard && self.text_edit.is_some() {
            self.commit_text_edit();
        }
        if let Some(error) = self.startup_error.clone() {
            ui::startup::show(ctx, self, &error);
            return;
        }
        self.handle_shortcuts(ctx);
        ui::sidebar::show(ctx, self);
        ui::header::show(ctx, self);
        ui::main::show(ctx, self);
        ui::properties::show(ctx, self);
        ui::text_editor::show(ctx, self);
        ui::context_menu::show(ctx, self);
        ui::dialogs::show(ctx, self);
        ui::windows::show(ctx, self);
        ui::toast::show(ctx, self);
        self.autosave_tick(ctx);
    }
}

fn safe_file_stem(name: &str) -> String {
    let mut stem: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect();
    while stem.contains("--") {
        stem = stem.replace("--", "-");
    }
    let stem = stem.trim_matches('-').to_owned();
    if stem.is_empty() {
        "whiteboard".to_owned()
    } else {
        stem
    }
}

impl Drop for SideboardApp {
    fn drop(&mut self) {
        if self.text_edit.is_some() {
            self.commit_text_edit();
        }
        if let (Some(repo), Some(session)) = (&mut self.repo, &mut self.session) {
            if session.dirty {
                session.document.touch();
                let _ = repo.persist_session(&session.document, session.scope_id);
            }
            let _ = repo.save_workspace();
        }
    }
}
