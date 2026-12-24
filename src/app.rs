use egui::{Align, Button, CentralPanel, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2};

use crate::actions::{self, AppAction, ViewMode};
use crate::theme::{self, MAX_CONTENT_WIDTH, ThemePalette, radius, spacing};
use crate::ui::icons::Icon;
use crate::ui::{status_bar, top_bar};

/// Root application state for Writelet.
pub struct WriteletApp {
    view_mode: ViewMode,
    sidebar_visible: bool,
    settings_open: bool,
}

impl WriteletApp {
    /// Initializes theme, bundled fonts, SVG image loaders, and disables
    /// egui's built-in keyboard zoom so Ctrl+=/-/0 can control editor font size.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|options| {
            options.zoom_with_keyboard = false;
        });

        Self {
            view_mode: ViewMode::Editor,
            sidebar_visible: false,
            settings_open: false,
        }
    }

    fn apply_action(&mut self, action: AppAction) {
        match action {
            AppAction::ToggleViewMode => {
                self.view_mode = self.view_mode.toggled();
            }
            AppAction::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
            }
            AppAction::ToggleSettings => {
                self.settings_open = !self.settings_open;
            }
        }
    }

    fn show_empty_state(&self, ui: &mut Ui, palette: &ThemePalette) {
        let mode_label = match self.view_mode {
            ViewMode::Editor => "Editor view",
            ViewMode::Preview => "Preview view",
        };

        let available = ui.available_size();
        ui.allocate_ui_with_layout(
            Vec2::new(available.x.min(MAX_CONTENT_WIDTH), available.y),
            Layout::top_down(Align::Center),
            |ui| {
                let vertical_pad = (available.y * 0.24).max(40.0);
                ui.add_space(vertical_pad);

                let icon_bg = egui::Rect::from_center_size(
                    ui.cursor().center_top() + egui::vec2(0.0, 28.0),
                    Vec2::splat(56.0),
                );
                ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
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

                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("{mode_label} · Press Ctrl+E to switch"))
                        .size(12.5)
                        .color(palette.text_muted),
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

                    ui.add_enabled(false, open_file_btn)
                        .on_disabled_hover_text("Opening files will be wired in Phase 2");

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

                    ui.add_enabled(false, open_folder_btn)
                        .on_disabled_hover_text("Folder tree will be wired in Phase 4");
                });
            },
        );
    }
}

impl eframe::App for WriteletApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let palette = ThemePalette::from_context(ui.ctx());

        for action in actions::poll_shortcuts(ui.ctx()) {
            self.apply_action(action);
        }

        for action in top_bar::show(
            ui,
            &palette,
            self.view_mode,
            self.sidebar_visible,
            self.settings_open,
        ) {
            self.apply_action(action);
        }

        status_bar::show(ui, &palette, "Untitled", false, 0, 0);

        let main_frame = Frame::NONE
            .fill(palette.bg_canvas)
            .inner_margin(Margin::symmetric(
                spacing::CONTENT_PADDING_X as i8,
                spacing::CONTENT_PADDING_Y as i8,
            ));

        CentralPanel::default().frame(main_frame).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                self.show_empty_state(ui, &palette);
            });
        });
    }
}
