use egui::{Align, Frame, Layout, Margin, RichText, Stroke, Ui};

use crate::theme::{ThemePalette, spacing};

/// Renders the calm bottom status bar showing path, saved state, and counts.
pub fn show(
    ui: &mut Ui,
    palette: &ThemePalette,
    path_label: &str,
    dirty: bool,
    words: usize,
    chars: usize,
) {
    let frame = Frame::NONE
        .fill(palette.bg_chrome)
        .inner_margin(Margin::symmetric(14, 4))
        .stroke(Stroke::new(1.0, palette.border));

    egui::Panel::bottom("status_bar")
        .exact_size(spacing::STATUS_BAR_HEIGHT)
        .show_separator_line(false)
        .frame(frame)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                // Left: file path and saved/unsaved state
                ui.label(
                    RichText::new(path_label)
                        .size(12.0)
                        .color(palette.text_secondary),
                );

                let (state_text, dot_color) = if dirty {
                    ("Unsaved", palette.unsaved_dot)
                } else {
                    ("Saved", palette.text_muted)
                };

                ui.add_space(6.0);
                let (dot_rect, _) =
                    ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
                ui.painter()
                    .circle_filled(dot_rect.center(), 3.0, dot_color);
                ui.label(RichText::new(state_text).size(11.5).color(if dirty {
                    palette.unsaved_dot
                } else {
                    palette.text_muted
                }));

                // Right: word and character counts
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{chars} chars"))
                            .size(11.5)
                            .color(palette.text_muted),
                    );
                    ui.label(RichText::new("·").size(11.5).color(palette.text_muted));
                    ui.label(
                        RichText::new(format!("{words} words"))
                            .size(11.5)
                            .color(palette.text_muted),
                    );
                });
            });
        });
}
