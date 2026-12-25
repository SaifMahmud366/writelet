use egui::containers::menu::MenuButton;
use egui::{Align, Button, Color32, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};

use crate::actions::{AppAction, ViewMode};
use crate::theme::{ThemePalette, radius, spacing};
use crate::ui::icons::{Icon, icon_button};

/// Renders the calm top navigation bar:
/// File menu (left), Editor | Preview segmented toggle (center), Settings button (right).
pub fn show(
    ui: &mut Ui,
    palette: &ThemePalette,
    view_mode: ViewMode,
    has_workspace: bool,
    sidebar_visible: bool,
    settings_open: bool,
    has_document: bool,
) -> Vec<AppAction> {
    let mut actions = Vec::new();

    let bar_frame = Frame::NONE
        .fill(palette.bg_chrome)
        .inner_margin(Margin::symmetric(12, 6));

    egui::Panel::top("top_bar")
        .exact_size(spacing::TOP_BAR_HEIGHT)
        .show_separator_line(true)
        .frame(bar_frame)
        .show(ui, |ui| {
            let full_rect = ui.max_rect();

            // Left: Sidebar toggle + File menu
            ui.horizontal(|ui| {
                ui.set_height(full_rect.height());
                ui.spacing_mut().item_spacing.x = 6.0;

                if has_workspace {
                    let tip = if sidebar_visible {
                        "Hide folder sidebar"
                    } else {
                        "Show folder sidebar"
                    };
                    if icon_button(
                        ui,
                        Icon::PanelLeft,
                        spacing::ICON_MD,
                        palette,
                        sidebar_visible,
                        tip,
                    )
                    .clicked()
                    {
                        actions.push(AppAction::ToggleSidebar);
                    }
                } else {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    let icon_rect =
                        egui::Rect::from_center_size(rect.center(), Vec2::splat(spacing::ICON_MD));
                    Icon::PanelLeft
                        .image(spacing::ICON_MD, palette.text_muted)
                        .paint_at(ui, icon_rect);
                    resp.on_hover_text("Open a folder to show the sidebar");
                }

                let file_btn =
                    Button::new(RichText::new("File").size(13.5).color(palette.text_primary))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(radius::SMALL)
                        .min_size(Vec2::new(44.0, 28.0));

                MenuButton::from_button(file_btn).ui(ui, |ui| {
                    ui.set_min_width(220.0);

                    if file_menu_item(ui, palette, Icon::FilePlus, "New", "Ctrl+N", true, "") {
                        actions.push(AppAction::NewFile);
                        ui.close();
                    }
                    if file_menu_item(ui, palette, Icon::File, "Open File", "Ctrl+O", true, "") {
                        actions.push(AppAction::OpenFile);
                        ui.close();
                    }
                    if file_menu_item(
                        ui,
                        palette,
                        Icon::FolderOpen,
                        "Open as Folder",
                        "Ctrl+Shift+O",
                        true,
                        "",
                    ) {
                        actions.push(AppAction::OpenFolder);
                        ui.close();
                    }
                    ui.separator();
                    if file_menu_item(
                        ui,
                        palette,
                        Icon::Save,
                        "Save",
                        "Ctrl+S",
                        has_document,
                        "Open or create a file to save",
                    ) {
                        actions.push(AppAction::Save);
                        ui.close();
                    }
                    if file_menu_item(
                        ui,
                        palette,
                        Icon::SaveAs,
                        "Save As",
                        "Ctrl+Shift+S",
                        has_document,
                        "Open or create a file to save",
                    ) {
                        actions.push(AppAction::SaveAs);
                        ui.close();
                    }
                });
            });

            // Center: Editor | Preview segmented toggle, centered over the entire bar width
            let toggle_width = 188.0;
            let toggle_height = 30.0;
            let toggle_rect = egui::Rect::from_center_size(
                full_rect.center(),
                Vec2::new(toggle_width, toggle_height),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(toggle_rect), |ui| {
                if let Some(next_mode) = segmented_toggle(ui, palette, view_mode)
                    && next_mode != view_mode
                {
                    actions.push(AppAction::ToggleViewMode);
                }
            });

            // Right: Settings button
            let right_rect = egui::Rect::from_min_max(
                egui::pos2(full_rect.right() - 40.0, full_rect.top()),
                full_rect.max,
            );
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(right_rect)
                    .layout(Layout::right_to_left(Align::Center)),
                |ui| {
                    if icon_button(
                        ui,
                        Icon::Settings,
                        spacing::ICON_MD,
                        palette,
                        settings_open,
                        "Settings (available in Phase 5)",
                    )
                    .clicked()
                    {
                        actions.push(AppAction::ToggleSettings);
                    }
                },
            );
        });

    actions
}

fn file_menu_item(
    ui: &mut Ui,
    palette: &ThemePalette,
    icon: Icon,
    label: &str,
    shortcut: &str,
    enabled: bool,
    disabled_tooltip: &str,
) -> bool {
    let fg = if enabled {
        palette.text_primary
    } else {
        palette.text_muted
    };
    let shortcut_color = palette.text_muted;

    let btn = Button::image_and_text(
        icon.image(
            spacing::ICON_SM,
            if enabled {
                palette.text_secondary
            } else {
                palette.text_muted
            },
        ),
        RichText::new(label).size(13.0).color(fg),
    )
    .shortcut_text(RichText::new(shortcut).size(11.5).color(shortcut_color))
    .fill(Color32::TRANSPARENT)
    .stroke(Stroke::NONE)
    .corner_radius(radius::SMALL)
    .min_size(Vec2::new(208.0, 28.0));

    let response = if enabled {
        ui.add(btn)
    } else {
        ui.add_enabled(false, btn)
            .on_disabled_hover_text(disabled_tooltip)
    };

    response.clicked()
}

fn segmented_toggle(ui: &mut Ui, palette: &ThemePalette, active: ViewMode) -> Option<ViewMode> {
    let mut selected = None;
    let outer_rect = ui.max_rect();

    ui.painter()
        .rect_filled(outer_rect, radius::PILL, palette.bg_hover);
    ui.painter().rect_stroke(
        outer_rect,
        radius::PILL,
        Stroke::new(1.0, palette.border),
        egui::StrokeKind::Inside,
    );

    let pad = 3.0;
    let half_w = (outer_rect.width() - pad * 2.0) * 0.5;
    let segment_h = outer_rect.height() - pad * 2.0;

    let segments = [
        (ViewMode::Editor, "Editor", Icon::PenLine, 0.0),
        (ViewMode::Preview, "Preview", Icon::Eye, half_w),
    ];

    for (mode, label, icon, offset_x) in segments {
        let seg_rect = egui::Rect::from_min_size(
            egui::pos2(outer_rect.left() + pad + offset_x, outer_rect.top() + pad),
            Vec2::new(half_w, segment_h),
        );
        let response = ui.interact(
            seg_rect,
            ui.scope_id().with(("mode_segment", label)),
            Sense::click(),
        );
        let is_active = mode == active;

        if is_active {
            ui.painter()
                .rect_filled(seg_rect, radius::SMALL, palette.bg_surface);
            ui.painter().rect_stroke(
                seg_rect,
                radius::SMALL,
                Stroke::new(1.0, palette.border),
                egui::StrokeKind::Inside,
            );
        } else if response.hovered() {
            ui.painter()
                .rect_filled(seg_rect, radius::SMALL, palette.bg_active);
        }

        let fg = if is_active {
            palette.accent
        } else if response.hovered() {
            palette.text_primary
        } else {
            palette.text_secondary
        };

        let icon_size = 13.5;
        let gap = 5.0;
        let galley =
            ui.painter()
                .layout_no_wrap(label.to_owned(), egui::FontId::proportional(12.5), fg);
        let total_w = icon_size + gap + galley.size().x;
        let start_x = seg_rect.center().x - total_w * 0.5;
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(start_x + icon_size * 0.5, seg_rect.center().y),
            Vec2::splat(icon_size),
        );
        icon.image(icon_size, fg).paint_at(ui, icon_rect);
        ui.painter().galley(
            egui::pos2(
                start_x + icon_size + gap,
                seg_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );

        if response
            .on_hover_text(format!("{label} (Ctrl+E to toggle)"))
            .clicked()
        {
            selected = Some(mode);
        }
    }

    selected
}
