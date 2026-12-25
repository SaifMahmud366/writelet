use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{Color32, Context, CornerRadius, FontData, FontFamily, Stroke, Style, Theme, Visuals};

const NOTO_SANS_BENGALI: &[u8] = include_bytes!("../../assets/fonts/NotoSansBengali-Regular.ttf");

/// Comfortable maximum content width for the editor and preview panes.
pub const MAX_CONTENT_WIDTH: f32 = 760.0;

/// Spacing and layout constants shared across the UI.
pub mod spacing {
    pub const TOP_BAR_HEIGHT: f32 = 44.0;
    pub const STATUS_BAR_HEIGHT: f32 = 28.0;
    pub const SIDEBAR_DEFAULT_WIDTH: f32 = 240.0;
    pub const SIDEBAR_MIN_WIDTH: f32 = 160.0;
    pub const SIDEBAR_MAX_WIDTH: f32 = 420.0;
    pub const CONTENT_PADDING_X: f32 = 24.0;
    pub const CONTENT_PADDING_Y: f32 = 20.0;
    pub const TOOLBAR_GAP: f32 = 8.0;
    pub const ICON_SM: f32 = 15.0;
    pub const ICON_MD: f32 = 16.0;
    pub const ICON_LG: f32 = 28.0;
}

/// Corner radii used throughout Writelet for soft, calm surfaces.
pub mod radius {
    use egui::CornerRadius;

    pub const SMALL: CornerRadius = CornerRadius::same(6);
    pub const MEDIUM: CornerRadius = CornerRadius::same(8);
    pub const LARGE: CornerRadius = CornerRadius::same(12);
    pub const PILL: CornerRadius = CornerRadius::same(9);
}

/// Complete color palette for a single theme variant (light or dark).
/// Every color in the application comes from this struct.
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg_canvas: Color32,
    pub bg_surface: Color32,
    pub bg_sidebar: Color32,
    pub bg_chrome: Color32,
    pub bg_hover: Color32,
    pub bg_active: Color32,
    pub bg_selected: Color32,
    pub border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_subtle: Color32,
    pub on_accent: Color32,
    pub unsaved_dot: Color32,
    pub danger: Color32,
    pub danger_subtle: Color32,
    pub code_bg: Color32,
    pub backdrop: Color32,
}

impl ThemePalette {
    /// Calm light palette with crisp ink text and a single muted-blue accent.
    pub const LIGHT: Self = Self {
        bg_canvas: Color32::from_rgb(252, 252, 253),
        bg_surface: Color32::from_rgb(255, 255, 255),
        bg_sidebar: Color32::from_rgb(245, 246, 248),
        bg_chrome: Color32::from_rgb(247, 248, 250),
        bg_hover: Color32::from_rgb(235, 237, 242),
        bg_active: Color32::from_rgb(225, 229, 237),
        bg_selected: Color32::from_rgb(226, 236, 252),
        border: Color32::from_rgb(222, 226, 234),
        text_primary: Color32::from_rgb(28, 32, 38),
        text_secondary: Color32::from_rgb(82, 91, 106),
        text_muted: Color32::from_rgb(130, 139, 154),
        accent: Color32::from_rgb(47, 108, 214),
        accent_hover: Color32::from_rgb(38, 92, 189),
        accent_subtle: Color32::from_rgb(230, 239, 253),
        on_accent: Color32::from_rgb(255, 255, 255),
        unsaved_dot: Color32::from_rgb(217, 119, 6),
        danger: Color32::from_rgb(198, 56, 56),
        danger_subtle: Color32::from_rgb(253, 236, 236),
        code_bg: Color32::from_rgb(242, 244, 247),
        backdrop: Color32::from_black_alpha(64),
    };

    /// Calm dark palette with soft slate surfaces and the same muted-blue accent.
    pub const DARK: Self = Self {
        bg_canvas: Color32::from_rgb(24, 26, 31),
        bg_surface: Color32::from_rgb(30, 33, 39),
        bg_sidebar: Color32::from_rgb(21, 23, 27),
        bg_chrome: Color32::from_rgb(26, 29, 34),
        bg_hover: Color32::from_rgb(40, 44, 52),
        bg_active: Color32::from_rgb(49, 54, 64),
        bg_selected: Color32::from_rgb(36, 52, 79),
        border: Color32::from_rgb(48, 52, 62),
        text_primary: Color32::from_rgb(228, 232, 238),
        text_secondary: Color32::from_rgb(164, 172, 186),
        text_muted: Color32::from_rgb(112, 120, 136),
        accent: Color32::from_rgb(92, 146, 240),
        accent_hover: Color32::from_rgb(116, 164, 246),
        accent_subtle: Color32::from_rgb(34, 49, 74),
        on_accent: Color32::from_rgb(18, 22, 28),
        unsaved_dot: Color32::from_rgb(245, 166, 65),
        danger: Color32::from_rgb(235, 98, 98),
        danger_subtle: Color32::from_rgb(64, 34, 36),
        code_bg: Color32::from_rgb(34, 38, 46),
        backdrop: Color32::from_black_alpha(128),
    };

    /// Returns the palette matching the currently active egui theme.
    pub fn from_context(ctx: &Context) -> Self {
        match ctx.theme() {
            Theme::Light => Self::LIGHT,
            Theme::Dark => Self::DARK,
        }
    }

    /// Builds egui `Visuals` configured with this palette.
    fn to_visuals(self, is_dark: bool) -> Visuals {
        let mut visuals = if is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.panel_fill = self.bg_canvas;
        visuals.window_fill = self.bg_surface;
        visuals.faint_bg_color = self.bg_chrome;
        visuals.extreme_bg_color = self.bg_surface;
        visuals.override_text_color = Some(self.text_primary);
        visuals.hyperlink_color = self.accent;
        visuals.warn_fg_color = self.unsaved_dot;
        visuals.error_fg_color = self.danger;

        visuals.window_corner_radius = radius::LARGE;
        visuals.window_stroke = Stroke::new(1.0, self.border);
        visuals.menu_corner_radius = radius::MEDIUM;

        visuals.selection.bg_fill = self.accent_subtle;
        visuals.selection.stroke = Stroke::new(1.0, self.accent);

        visuals.widgets.noninteractive.bg_fill = self.bg_canvas;
        visuals.widgets.noninteractive.weak_bg_fill = self.bg_canvas;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = radius::SMALL;

        visuals.widgets.inactive.bg_fill = self.bg_chrome;
        visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_secondary);
        visuals.widgets.inactive.corner_radius = radius::SMALL;

        visuals.widgets.hovered.bg_fill = self.bg_hover;
        visuals.widgets.hovered.weak_bg_fill = self.bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.corner_radius = radius::SMALL;

        visuals.widgets.active.bg_fill = self.bg_active;
        visuals.widgets.active.weak_bg_fill = self.bg_active;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.corner_radius = radius::SMALL;

        visuals.widgets.open.bg_fill = self.bg_hover;
        visuals.widgets.open.weak_bg_fill = self.bg_hover;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.open.corner_radius = radius::SMALL;

        visuals.text_edit_bg_color = Some(self.bg_canvas);
        visuals.popup_shadow.color = Color32::from_black_alpha(if is_dark { 90 } else { 28 });

        visuals
    }
}

/// Applies both light and dark Writelet styles so the app follows the OS theme live.
pub fn apply_theme(ctx: &Context) {
    ctx.set_theme(egui::ThemePreference::System);
    ctx.set_visuals_of(Theme::Light, ThemePalette::LIGHT.to_visuals(false));
    ctx.set_visuals_of(Theme::Dark, ThemePalette::DARK.to_visuals(true));

    ctx.all_styles_mut(|style: &mut Style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.window_margin = egui::Margin::same(16);
        style.spacing.interact_size = egui::vec2(28.0, 28.0);
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.scroll.bar_inner_margin = 2.0;
        style.visuals.slider_trailing_fill = true;
        style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);
    });
}

/// Registers the bundled Noto Sans Bengali font as a fallback for both
/// proportional and monospace families so Bangla renders reliably everywhere.
pub fn install_fonts(ctx: &Context) {
    ctx.add_font(FontInsert::new(
        "noto_sans_bengali",
        FontData::from_static(NOTO_SANS_BENGALI),
        vec![
            InsertFontFamily {
                family: FontFamily::Proportional,
                priority: FontPriority::Lowest,
            },
            InsertFontFamily {
                family: FontFamily::Monospace,
                priority: FontPriority::Lowest,
            },
        ],
    ));
}
