use egui::{Color32, Image, ImageSource, Response, Sense, Ui, Vec2};

use crate::theme::ThemePalette;

/// Embedded Lucide-style icons with white strokes tinted dynamically to the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    File,
    FilePlus,
    FileText,
    Folder,
    FolderOpen,
    Save,
    SaveAs,
    Settings,
    PenLine,
    Eye,
    PanelLeft,
    ChevronRight,
    ChevronDown,
    Refresh,
    CollapseAll,
    Close,
    AlertCircle,
}

impl Icon {
    fn source(self) -> ImageSource<'static> {
        let (uri, bytes): (&'static str, &'static [u8]) = match self {
            Self::File => (
                "bytes://icons/file.svg",
                include_bytes!("../../assets/icons/file.svg"),
            ),
            Self::FilePlus => (
                "bytes://icons/file-plus.svg",
                include_bytes!("../../assets/icons/file-plus.svg"),
            ),
            Self::FileText => (
                "bytes://icons/file-text.svg",
                include_bytes!("../../assets/icons/file-text.svg"),
            ),
            Self::Folder => (
                "bytes://icons/folder.svg",
                include_bytes!("../../assets/icons/folder.svg"),
            ),
            Self::FolderOpen => (
                "bytes://icons/folder-open.svg",
                include_bytes!("../../assets/icons/folder-open.svg"),
            ),
            Self::Save => (
                "bytes://icons/save.svg",
                include_bytes!("../../assets/icons/save.svg"),
            ),
            Self::SaveAs => (
                "bytes://icons/save-as.svg",
                include_bytes!("../../assets/icons/save-as.svg"),
            ),
            Self::Settings => (
                "bytes://icons/settings.svg",
                include_bytes!("../../assets/icons/settings.svg"),
            ),
            Self::PenLine => (
                "bytes://icons/pen-line.svg",
                include_bytes!("../../assets/icons/pen-line.svg"),
            ),
            Self::Eye => (
                "bytes://icons/eye.svg",
                include_bytes!("../../assets/icons/eye.svg"),
            ),
            Self::PanelLeft => (
                "bytes://icons/panel-left.svg",
                include_bytes!("../../assets/icons/panel-left.svg"),
            ),
            Self::ChevronRight => (
                "bytes://icons/chevron-right.svg",
                include_bytes!("../../assets/icons/chevron-right.svg"),
            ),
            Self::ChevronDown => (
                "bytes://icons/chevron-down.svg",
                include_bytes!("../../assets/icons/chevron-down.svg"),
            ),
            Self::Refresh => (
                "bytes://icons/refresh.svg",
                include_bytes!("../../assets/icons/refresh.svg"),
            ),
            Self::CollapseAll => (
                "bytes://icons/collapse-all.svg",
                include_bytes!("../../assets/icons/collapse-all.svg"),
            ),
            Self::Close => (
                "bytes://icons/x.svg",
                include_bytes!("../../assets/icons/x.svg"),
            ),
            Self::AlertCircle => (
                "bytes://icons/alert-circle.svg",
                include_bytes!("../../assets/icons/alert-circle.svg"),
            ),
        };
        ImageSource::Bytes {
            uri: std::borrow::Cow::Borrowed(uri),
            bytes: egui::load::Bytes::Static(bytes),
        }
    }

    /// Creates an `egui::Image` sized and tinted for the given color.
    pub fn image(self, size: f32, tint: Color32) -> Image<'static> {
        Image::new(self.source())
            .fit_to_exact_size(Vec2::splat(size))
            .tint(tint)
    }
}

/// Renders a quiet square icon button with clear hover and active states.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    palette: &ThemePalette,
    active: bool,
    tooltip: &str,
) -> Response {
    let button_size = Vec2::splat(30.0);
    let (rect, response) = ui.allocate_exact_size(button_size, Sense::click());

    let bg = if active {
        palette.bg_selected
    } else if response.is_pointer_button_down_on() {
        palette.bg_active
    } else if response.hovered() {
        palette.bg_hover
    } else {
        Color32::TRANSPARENT
    };

    let fg = if active {
        palette.accent
    } else if response.hovered() {
        palette.text_primary
    } else {
        palette.text_secondary
    };

    ui.painter().rect_filled(rect, 6.0, bg);
    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(size));
    icon.image(size, fg).paint_at(ui, icon_rect);

    response.on_hover_text(tooltip)
}
