use std::path::{Path, PathBuf};

use egui::{
    Align, Button, Color32, Context, Frame, Id, Key, Layout, Margin, Modal, RichText, Stroke, Vec2,
};
use rfd::FileDialog;

use crate::theme::{ThemePalette, radius, spacing};
use crate::ui::icons::Icon;

/// User decision from the unsaved-changes confirmation modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsavedChoice {
    Save,
    Discard,
    Cancel,
}

/// Opens a native file picker filtered for Markdown and plain-text files.
pub fn pick_open_file(start_dir: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = FileDialog::new()
        .add_filter("Markdown & Text", &["md", "markdown", "txt"])
        .add_filter("All Files", &["*"]);
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_file()
}

/// Opens a native folder picker for the sidebar workspace.
pub fn pick_open_folder(start_dir: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = FileDialog::new();
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_folder()
}

/// Opens a native save-file dialog, pre-filling the current name or `untitled.md`.
pub fn pick_save_file(current_path: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = FileDialog::new()
        .add_filter("Markdown", &["md", "markdown"])
        .add_filter("Text", &["txt"])
        .add_filter("All Files", &["*"]);

    if let Some(path) = current_path {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            dialog = dialog.set_directory(parent);
        }
        if let Some(name) = path.file_name() {
            dialog = dialog.set_file_name(name.to_string_lossy());
        }
    } else {
        dialog = dialog.set_file_name("untitled.md");
    }

    dialog.save_file()
}

/// Displays a modal asking Save / Discard / Cancel before discarding unsaved edits.
pub fn show_unsaved_dialog(
    ctx: &Context,
    palette: &ThemePalette,
    document_name: &str,
) -> Option<UnsavedChoice> {
    let mut choice = None;
    let modal_frame = modal_surface_frame(palette);

    let response = Modal::new(Id::unique("unsaved_changes_modal"))
        .frame(modal_frame)
        .backdrop_color(Color32::from_black_alpha(120))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.horizontal(|ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                Icon::AlertCircle
                    .image(20.0, palette.unsaved_dot)
                    .paint_at(ui, icon_rect);
                ui.label(
                    RichText::new("Unsaved changes")
                        .size(16.0)
                        .strong()
                        .color(palette.text_primary),
                );
            });

            ui.add_space(10.0);
            ui.label(
                RichText::new(format!(
                    "\"{document_name}\" has unsaved changes. Save them before continuing?"
                ))
                .size(13.5)
                .color(palette.text_secondary),
            );

            ui.add_space(20.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                let save_btn =
                    Button::new(RichText::new("Save").size(13.0).color(palette.on_accent))
                        .fill(palette.accent)
                        .stroke(Stroke::NONE)
                        .corner_radius(radius::SMALL)
                        .min_size(Vec2::new(76.0, 32.0));
                if ui.add(save_btn).clicked() {
                    choice = Some(UnsavedChoice::Save);
                }

                let discard_btn =
                    Button::new(RichText::new("Discard").size(13.0).color(palette.danger))
                        .fill(palette.danger_subtle)
                        .stroke(Stroke::NONE)
                        .corner_radius(radius::SMALL)
                        .min_size(Vec2::new(82.0, 32.0));
                if ui.add(discard_btn).clicked() {
                    choice = Some(UnsavedChoice::Discard);
                }

                let cancel_btn = Button::new(
                    RichText::new("Cancel")
                        .size(13.0)
                        .color(palette.text_primary),
                )
                .fill(palette.bg_hover)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(radius::SMALL)
                .min_size(Vec2::new(76.0, 32.0));
                if ui.add(cancel_btn).clicked() {
                    choice = Some(UnsavedChoice::Cancel);
                }
            });
        });

    if choice.is_none() && (response.should_close() || ctx.input(|i| i.key_pressed(Key::Escape))) {
        choice = Some(UnsavedChoice::Cancel);
    }

    choice
}

/// Displays a friendly error modal and returns `true` when dismissed.
pub fn show_error_dialog(
    ctx: &Context,
    palette: &ThemePalette,
    title: &str,
    message: &str,
) -> bool {
    let mut dismissed = false;
    let modal_frame = modal_surface_frame(palette);

    let response = Modal::new(Id::unique("error_dialog_modal"))
        .frame(modal_frame)
        .backdrop_color(Color32::from_black_alpha(120))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.horizontal(|ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                Icon::AlertCircle
                    .image(spacing::ICON_MD + 4.0, palette.danger)
                    .paint_at(ui, icon_rect);
                ui.label(
                    RichText::new(title)
                        .size(16.0)
                        .strong()
                        .color(palette.text_primary),
                );
            });

            ui.add_space(10.0);
            ui.label(
                RichText::new(message)
                    .size(13.5)
                    .color(palette.text_secondary),
            );

            ui.add_space(20.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ok_btn = Button::new(RichText::new("OK").size(13.0).color(palette.on_accent))
                    .fill(palette.accent)
                    .stroke(Stroke::NONE)
                    .corner_radius(radius::SMALL)
                    .min_size(Vec2::new(72.0, 32.0));
                if ui.add(ok_btn).clicked() {
                    dismissed = true;
                }
            });
        });

    dismissed || response.should_close() || ctx.input(|i| i.key_pressed(Key::Escape))
}

fn modal_surface_frame(palette: &ThemePalette) -> Frame {
    Frame::NONE
        .fill(palette.bg_surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(radius::LARGE)
        .inner_margin(Margin::same(20))
}
