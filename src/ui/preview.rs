use std::path::Path;

use egui::{Id, Margin, Ui};
use egui_commonmark::{CommonMarkCache, CommonMarkScrollOptions, CommonMarkViewer};

use crate::document::Document;
use crate::theme::{MAX_CONTENT_WIDTH, spacing};

/// Holds the cached CommonMark parser/layout state for the preview pane.
#[derive(Default)]
pub struct PreviewState {
    cache: CommonMarkCache,
    cached_key: Option<(u64, u64)>,
}

impl PreviewState {
    /// Renders a read-only, viewport-cached Markdown preview centered to `MAX_CONTENT_WIDTH`.
    /// Updates live from `document.text()`, including unsaved edits.
    pub fn show(&mut self, ui: &mut Ui, document: &Document, doc_id: u64) {
        let preview_id = Id::unique("writelet_markdown_preview");
        let current_key = (doc_id, document.revision());
        if self.cached_key != Some(current_key) {
            self.cache.clear_viewer(&preview_id);
            self.cached_key = Some(current_key);
        }

        let total_w = ui.available_width();
        let content_w =
            (total_w - spacing::CONTENT_PADDING_X * 2.0).clamp(220.0, MAX_CONTENT_WIDTH);
        let side_pad = ((total_w - content_w) * 0.5).max(spacing::CONTENT_PADDING_X);

        let mut viewer = CommonMarkViewer::new()
            .max_image_width(Some(content_w as usize))
            .table_column_spacing(16.0)
            .show_alt_text_on_hover(true);

        if let Some(scheme) = document.path().and_then(file_dir_uri_scheme) {
            viewer = viewer.default_implicit_uri_scheme(scheme);
        }

        let scroll_options = CommonMarkScrollOptions::default()
            .viewport_cache(true)
            .content_margin(Margin::symmetric(0, spacing::CONTENT_PADDING_Y as i8));

        ui.horizontal_top(|ui| {
            ui.add_space(side_pad);
            ui.allocate_ui(egui::vec2(content_w, ui.available_height()), |ui| {
                ui.set_width(content_w);
                viewer.show_scrollable(
                    preview_id,
                    ui,
                    &mut self.cache,
                    &scroll_options,
                    document.text(),
                );
            });
        });
    }
}

/// Converts a document's parent directory into a `file://` URI prefix so
/// relative image paths inside Markdown resolve against the file's folder.
fn file_dir_uri_scheme(path: &Path) -> Option<String> {
    let dir = path.parent()?;
    let normalized = dir.to_string_lossy().replace('\\', "/");
    if normalized.is_empty() {
        return None;
    }
    let with_leading_slash = if normalized.starts_with('/') {
        normalized
    } else {
        format!("/{normalized}")
    };
    Some(format!("file://{with_leading_slash}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_unix_file_uri_scheme() {
        let uri = file_dir_uri_scheme(Path::new("/home/user/notes/todo.md")).unwrap();
        assert_eq!(uri, "file:///home/user/notes/");
    }

    #[test]
    fn returns_none_for_bare_filename() {
        assert_eq!(file_dir_uri_scheme(Path::new("todo.md")), None);
    }
}
