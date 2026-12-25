use std::path::PathBuf;

use egui::{
    Align, Button, CentralPanel, Context, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2,
    ViewportCommand,
};

use crate::actions::{self, AppAction, ViewMode};
use crate::config::Settings;
use crate::document::Document;
use crate::theme::{self, MAX_CONTENT_WIDTH, ThemePalette, radius, spacing};
use crate::ui::dialogs::{self, UnsavedChoice};
use crate::ui::icons::Icon;
use crate::ui::sidebar::SidebarAction;
use crate::ui::{editor, preview, settings, sidebar, status_bar, top_bar};
use crate::workspace::Workspace;

/// Action deferred until the user resolves the unsaved-changes confirmation modal.
#[derive(Clone, Debug)]
enum PendingAction {
    NewFile,
    OpenFile,
    SwitchFile(PathBuf),
    CloseApp,
}

/// Root application state for Writelet.
pub struct WriteletApp {
    view_mode: ViewMode,
    sidebar_visible: bool,
    settings_open: bool,
    settings: Settings,
    config_path: Option<PathBuf>,
    workspace: Option<Workspace>,
    document: Option<Document>,
    doc_id: u64,
    preview: preview::PreviewState,
    pending_action: Option<PendingAction>,
    error_dialog: Option<(String, String)>,
    allow_close: bool,
    focus_editor: bool,
    last_title: String,
}

impl WriteletApp {
    /// Initializes theme, bundled fonts, SVG image loaders, restores settings,
    /// and disables egui's built-in keyboard zoom so Ctrl+=/-/0 control editor font size.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|options| {
            options.zoom_with_keyboard = false;
        });

        let config_path = Settings::config_path();
        let loaded_settings = Settings::load_default();

        Self {
            view_mode: ViewMode::Editor,
            sidebar_visible: false,
            settings_open: false,
            settings: loaded_settings,
            config_path,
            workspace: None,
            document: None,
            doc_id: 0,
            preview: preview::PreviewState::default(),
            pending_action: None,
            error_dialog: None,
            allow_close: false,
            focus_editor: false,
            last_title: "Writelet".to_owned(),
        }
    }

    fn has_unsaved_changes(&self) -> bool {
        self.document.as_ref().is_some_and(Document::is_dirty)
    }

    fn persist_settings(&mut self) {
        if let Err(msg) = self.settings.save_default() {
            self.error_dialog = Some(("Could not save settings".to_owned(), msg));
        }
    }

    fn apply_action(&mut self, action: AppAction, ctx: &Context) {
        match action {
            AppAction::NewFile => self.request_or_run(PendingAction::NewFile, ctx),
            AppAction::OpenFile => self.request_or_run(PendingAction::OpenFile, ctx),
            AppAction::OpenFolder => self.open_folder(),
            AppAction::Save => {
                self.save_current();
            }
            AppAction::SaveAs => {
                self.save_current_as();
            }
            AppAction::ToggleViewMode => {
                self.view_mode = self.view_mode.toggled();
                if self.view_mode == ViewMode::Editor {
                    self.focus_editor = true;
                }
            }
            AppAction::ToggleSidebar => {
                if self.workspace.is_some() {
                    self.sidebar_visible = !self.sidebar_visible;
                }
            }
            AppAction::ToggleSettings => {
                self.settings_open = !self.settings_open;
            }
            AppAction::IncreaseFontSize => {
                let prev = self.settings.font_size;
                self.settings.increase_font_size(1.0);
                if (self.settings.font_size - prev).abs() > f32::EPSILON {
                    self.persist_settings();
                }
            }
            AppAction::DecreaseFontSize => {
                let prev = self.settings.font_size;
                self.settings.decrease_font_size(1.0);
                if (self.settings.font_size - prev).abs() > f32::EPSILON {
                    self.persist_settings();
                }
            }
            AppAction::ResetFontSize => {
                let prev = self.settings.font_size;
                self.settings.reset_font_size();
                if (self.settings.font_size - prev).abs() > f32::EPSILON {
                    self.persist_settings();
                }
            }
        }
    }

    fn open_folder(&mut self) {
        let start_dir = self
            .workspace
            .as_ref()
            .map(Workspace::root_path)
            .or_else(|| {
                self.document
                    .as_ref()
                    .and_then(Document::path)
                    .and_then(|p| p.parent())
            });

        let Some(folder_path) = dialogs::pick_open_folder(start_dir) else {
            return;
        };

        match Workspace::open(folder_path) {
            Ok(ws) => {
                self.workspace = Some(ws);
                self.sidebar_visible = true;
            }
            Err(msg) => {
                self.error_dialog = Some(("Could not open folder".to_owned(), msg));
            }
        }
    }

    fn handle_sidebar_action(&mut self, action: SidebarAction, ctx: &Context) {
        match action {
            SidebarAction::OpenFile(path) => {
                if self.document.as_ref().and_then(Document::path) == Some(path.as_path()) {
                    return;
                }
                self.request_or_run(PendingAction::SwitchFile(path), ctx);
            }
            SidebarAction::ToggleDir(path) => {
                if let Some(ws) = self.workspace.as_mut()
                    && let Err(msg) = ws.toggle_dir(&path)
                {
                    self.error_dialog = Some(("Could not read folder".to_owned(), msg));
                }
            }
            SidebarAction::Refresh => {
                if let Some(ws) = self.workspace.as_mut()
                    && let Err(msg) = ws.refresh()
                {
                    self.error_dialog = Some(("Could not refresh folder".to_owned(), msg));
                }
            }
            SidebarAction::CollapseAll => {
                if let Some(ws) = self.workspace.as_mut() {
                    ws.collapse_all();
                }
            }
        }
    }

    fn request_or_run(&mut self, action: PendingAction, ctx: &Context) {
        if self.has_unsaved_changes() {
            self.pending_action = Some(action);
        } else {
            self.execute_pending(action, ctx);
        }
    }

    fn execute_pending(&mut self, action: PendingAction, ctx: &Context) {
        match action {
            PendingAction::NewFile => {
                self.document = Some(Document::new_untitled());
                self.doc_id = self.doc_id.wrapping_add(1);
                self.view_mode = ViewMode::Editor;
                self.focus_editor = true;
            }
            PendingAction::OpenFile => {
                let start_dir = self
                    .document
                    .as_ref()
                    .and_then(Document::path)
                    .and_then(|p| p.parent())
                    .or_else(|| self.workspace.as_ref().map(Workspace::root_path));
                if let Some(path) = dialogs::pick_open_file(start_dir) {
                    self.load_file(path);
                }
            }
            PendingAction::SwitchFile(path) => {
                self.load_file(path);
            }
            PendingAction::CloseApp => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn load_file(&mut self, path: PathBuf) {
        match Document::open(path) {
            Ok(doc) => {
                self.document = Some(doc);
                self.doc_id = self.doc_id.wrapping_add(1);
                self.focus_editor = self.view_mode == ViewMode::Editor;
            }
            Err(msg) => {
                self.error_dialog = Some(("Could not open file".to_owned(), msg));
            }
        }
    }

    /// Saves the active document (opening Save As if untitled).
    /// Returns `true` if the save completed, `false` if canceled or failed.
    fn save_current(&mut self) -> bool {
        let Some(doc) = self.document.as_ref() else {
            return false;
        };

        if doc.path().is_none() {
            return self.save_current_as();
        }

        let Some(doc) = self.document.as_mut() else {
            return false;
        };

        match doc.save() {
            Ok(()) => true,
            Err(msg) => {
                self.error_dialog = Some(("Could not save file".to_owned(), msg));
                false
            }
        }
    }

    /// Prompts for a destination path and writes the active document atomically.
    /// Returns `true` if saved, `false` if canceled or failed.
    fn save_current_as(&mut self) -> bool {
        let current_path = self
            .document
            .as_ref()
            .and_then(Document::path)
            .map(ToOwned::to_owned);

        let Some(path) = dialogs::pick_save_file(current_path.as_deref()) else {
            return false;
        };

        let Some(doc) = self.document.as_mut() else {
            return false;
        };

        match doc.save_as(path.clone()) {
            Ok(()) => {
                // Keep the folder tree in sync if the newly saved file lives inside it.
                if let Some(ws) = self.workspace.as_mut()
                    && path.starts_with(ws.root_path())
                {
                    let _ = ws.refresh();
                }
                true
            }
            Err(msg) => {
                self.error_dialog = Some(("Could not save file".to_owned(), msg));
                false
            }
        }
    }

    fn sync_window_title(&mut self, ctx: &Context) {
        let title = self
            .document
            .as_ref()
            .map(Document::window_title)
            .unwrap_or_else(|| "Writelet".to_owned());

        if title != self.last_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
    }

    fn handle_close_request(&mut self, ctx: &Context) {
        if self.allow_close {
            return;
        }

        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested && self.has_unsaved_changes() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pending_action = Some(PendingAction::CloseApp);
        }
    }

    fn handle_modals(&mut self, ctx: &Context, palette: &ThemePalette) {
        // Error dialog takes precedence so the user sees why an action failed.
        if let Some((title, message)) = self.error_dialog.clone() {
            if dialogs::show_error_dialog(ctx, palette, &title, &message) {
                self.error_dialog = None;
            }
            return;
        }

        if let Some(pending) = self.pending_action.clone() {
            let doc_name = self
                .document
                .as_ref()
                .map(Document::file_name)
                .unwrap_or_else(|| "Untitled".to_owned());

            if let Some(choice) = dialogs::show_unsaved_dialog(ctx, palette, &doc_name) {
                self.pending_action = None;
                match choice {
                    UnsavedChoice::Save => {
                        if self.save_current() {
                            self.execute_pending(pending, ctx);
                        }
                    }
                    UnsavedChoice::Discard => {
                        self.execute_pending(pending, ctx);
                    }
                    UnsavedChoice::Cancel => {}
                }
            }
            return;
        }

        if self.settings_open {
            let outcome = settings::show(
                ctx,
                palette,
                &mut self.settings,
                self.config_path.as_deref(),
            );
            if outcome.should_persist {
                self.persist_settings();
            }
            if outcome.should_close {
                self.settings_open = false;
            }
        }
    }

    fn show_empty_state(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let available = ui.available_size();
        ui.allocate_ui_with_layout(
            Vec2::new(available.x.min(MAX_CONTENT_WIDTH), available.y),
            Layout::top_down(Align::Center),
            |ui| {
                let vertical_pad = (available.y * 0.24).max(40.0);
                ui.add_space(vertical_pad);

                let (icon_bg, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(icon_bg, radius::LARGE, palette.accent_subtle);
                let icon_rect =
                    egui::Rect::from_center_size(icon_bg.center(), Vec2::splat(spacing::ICON_LG));
                Icon::FileText
                    .image(spacing::ICON_LG, palette.accent)
                    .paint_at(ui, icon_rect);

                ui.add_space(18.0);
                ui.label(
                    RichText::new("Writelet")
                        .size(26.0)
                        .strong()
                        .color(palette.text_primary),
                );

                ui.add_space(6.0);
                ui.label(
                    RichText::new("A calm, lightweight Markdown editor.")
                        .size(14.5)
                        .color(palette.text_secondary),
                );

                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    let buttons_w = 276.0;
                    let pad = ((ui.available_width() - buttons_w) * 0.5).max(0.0);
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = 12.0;

                    let open_file_btn = Button::image_and_text(
                        Icon::File.image(spacing::ICON_SM, palette.on_accent),
                        RichText::new("Open File")
                            .size(13.5)
                            .color(palette.on_accent),
                    )
                    .fill(palette.accent)
                    .stroke(Stroke::NONE)
                    .corner_radius(radius::MEDIUM)
                    .min_size(Vec2::new(132.0, 36.0));

                    if ui.add(open_file_btn).clicked() {
                        self.execute_pending(PendingAction::OpenFile, ui.ctx());
                    }

                    let open_folder_btn = Button::image_and_text(
                        Icon::FolderOpen.image(spacing::ICON_SM, palette.text_primary),
                        RichText::new("Open Folder")
                            .size(13.5)
                            .color(palette.text_primary),
                    )
                    .fill(palette.bg_surface)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(radius::MEDIUM)
                    .min_size(Vec2::new(132.0, 36.0));

                    if ui.add(open_folder_btn).clicked() {
                        self.open_folder();
                    }
                });

                ui.add_space(14.0);
                let new_btn = Button::new(
                    RichText::new("or start a new document (Ctrl+N)")
                        .size(12.5)
                        .color(palette.text_muted),
                )
                .fill(egui::Color32::TRANSPARENT)
                .stroke(Stroke::NONE);
                if ui.add(new_btn).clicked() {
                    self.execute_pending(PendingAction::NewFile, ui.ctx());
                }
            },
        );
    }
}

impl eframe::App for WriteletApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let palette = ThemePalette::from_context(&ctx);

        self.handle_close_request(&ctx);

        // Allow font size shortcuts even while Settings modal is open,
        // and block other global shortcuts during confirmation/error modals.
        if self.pending_action.is_none() && self.error_dialog.is_none() {
            for action in actions::poll_shortcuts(&ctx) {
                if self.settings_open
                    && !matches!(
                        action,
                        AppAction::IncreaseFontSize
                            | AppAction::DecreaseFontSize
                            | AppAction::ResetFontSize
                    )
                {
                    continue;
                }
                self.apply_action(action, &ctx);
            }
        }

        let has_workspace = self.workspace.is_some();
        let has_document = self.document.is_some();
        for action in top_bar::show(
            ui,
            &palette,
            self.view_mode,
            has_workspace,
            self.sidebar_visible,
            self.settings_open,
            has_document,
        ) {
            self.apply_action(action, &ctx);
        }

        let (path_label, dirty, words, chars) = match self.document.as_ref() {
            Some(doc) => (
                doc.display_path(),
                doc.is_dirty(),
                doc.word_count(),
                doc.char_count(),
            ),
            None => ("No file open".to_owned(), false, 0, 0),
        };
        status_bar::show(ui, &palette, &path_label, dirty, words, chars);

        if self.sidebar_visible
            && let Some(ws) = self.workspace.as_ref()
        {
            let open_path = self.document.as_ref().and_then(Document::path);
            if let Some(sidebar_action) = sidebar::show(ui, &palette, ws, open_path) {
                self.handle_sidebar_action(sidebar_action, &ctx);
            }
        }

        let main_frame = Frame::NONE
            .fill(palette.bg_canvas)
            .inner_margin(Margin::ZERO);
        CentralPanel::default().frame(main_frame).show(ui, |ui| {
            let focus = std::mem::take(&mut self.focus_editor);
            let doc_id = self.doc_id;
            match (&mut self.document, self.view_mode) {
                (Some(doc), ViewMode::Editor) => {
                    editor::show(ui, &palette, doc, self.settings.font_size, focus);
                }
                (Some(doc), ViewMode::Preview) => {
                    self.preview.show(ui, doc, doc_id);
                }
                (None, _) => {
                    ui.vertical_centered(|ui| {
                        self.show_empty_state(ui, &palette);
                    });
                }
            }
        });

        self.handle_modals(&ctx, &palette);
        self.sync_window_title(&ctx);
    }
}
