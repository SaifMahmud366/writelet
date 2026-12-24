use egui::{Color32, FontId, Frame, Id, Margin, ScrollArea, TextEdit, Ui, Vec2};

use crate::document::Document;
use crate::theme::{MAX_CONTENT_WIDTH, ThemePalette, spacing};

/// Default editor font size in logical pixels (configurable in Phase 5).
pub const DEFAULT_FONT_SIZE: f32 = 15.0;

/// Renders the centered, softly wrapped multiline plain-text editor.
/// Returns `true` if the document text was edited during this frame.
pub fn show(
    ui: &mut Ui,
    palette: &ThemePalette,
    document: &mut Document,
    font_size: f32,
    request_focus: bool,
) -> bool {
    let available = ui.available_size();
    let editor_id = Id::unique("writelet_main_editor");
    let mut changed = false;

    ScrollArea::vertical()
        .id_salt("editor_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let content_w =
                (available.x - spacing::CONTENT_PADDING_X * 2.0).clamp(220.0, MAX_CONTENT_WIDTH);
            let side_pad =
                ((ui.available_width() - content_w) * 0.5).max(spacing::CONTENT_PADDING_X);
            let min_editor_h = (available.y - spacing::CONTENT_PADDING_Y * 2.0).max(200.0);

            Frame::NONE
                .inner_margin(Margin {
                    left: side_pad as i8,
                    right: side_pad as i8,
                    top: spacing::CONTENT_PADDING_Y as i8,
                    bottom: (spacing::CONTENT_PADDING_Y * 2.0) as i8,
                })
                .show(ui, |ui| {
                    ui.set_width(content_w);

                    let response = ui.add_sized(
                        Vec2::new(content_w, min_editor_h),
                        TextEdit::multiline(document.text_mut())
                            .id(editor_id)
                            .font(FontId::proportional(font_size))
                            .text_color(palette.text_primary)
                            .hint_text("Start writing Markdown…")
                            .frame(Frame::NONE)
                            .background_color(Color32::TRANSPARENT)
                            .desired_width(content_w)
                            .lock_focus(true),
                    );

                    if request_focus {
                        response.request_focus();
                    }

                    if response.changed() {
                        document.mark_edited();
                        changed = true;
                    }
                });
        });

    changed
}
