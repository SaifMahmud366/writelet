use std::path::{Path, PathBuf};

use egui::{Align, Color32, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense, Ui, Vec2};

use crate::theme::{ThemePalette, radius, spacing};
use crate::ui::icons::{Icon, icon_button};
use crate::workspace::{TreeNode, Workspace};

/// Commands emitted by user interactions in the folder tree sidebar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarAction {
    OpenFile(PathBuf),
    ToggleDir(PathBuf),
    Refresh,
    CollapseAll,
}

/// Renders the collapsible left folder tree sidebar.
pub fn show(
    ui: &mut Ui,
    palette: &ThemePalette,
    workspace: &Workspace,
    open_file: Option<&Path>,
) -> Option<SidebarAction> {
    let mut action = None;

    let frame = Frame::NONE
        .fill(palette.bg_sidebar)
        .inner_margin(Margin::symmetric(8, 8));

    egui::Panel::left("folder_sidebar")
        .resizable(true)
        .default_size(spacing::SIDEBAR_DEFAULT_WIDTH)
        .min_size(spacing::SIDEBAR_MIN_WIDTH)
        .max_size(spacing::SIDEBAR_MAX_WIDTH)
        .show_separator_line(true)
        .frame(frame)
        .show(ui, |ui| {
            // Header row: folder name + Refresh + Collapse All
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                let root = workspace.root();
                let header_w = (ui.available_width() - 68.0).max(40.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(header_w, 28.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&root.name)
                                    .size(12.5)
                                    .strong()
                                    .color(palette.text_secondary),
                            )
                            .truncate(),
                        )
                        .on_hover_text(root.path.display().to_string());
                    },
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if icon_button(
                        ui,
                        Icon::CollapseAll,
                        14.0,
                        palette,
                        false,
                        "Collapse all folders",
                    )
                    .clicked()
                    {
                        action = Some(SidebarAction::CollapseAll);
                    }
                    if icon_button(ui, Icon::Refresh, 14.0, palette, false, "Refresh folder")
                        .clicked()
                    {
                        action = Some(SidebarAction::Refresh);
                    }
                });
            });

            ui.add_space(6.0);

            ScrollArea::vertical()
                .id_salt("sidebar_tree_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if let Some(children) = workspace.root().children.as_ref() {
                        if children.is_empty() {
                            empty_folder_label(ui, palette, 0);
                        } else {
                            for node in children {
                                draw_node(ui, palette, node, 0, open_file, &mut action);
                            }
                        }
                    }
                });
        });

    action
}

fn draw_node(
    ui: &mut Ui,
    palette: &ThemePalette,
    node: &TreeNode,
    depth: usize,
    open_file: Option<&Path>,
    action: &mut Option<SidebarAction>,
) {
    let row_height = 26.0;
    let indent = depth as f32 * 14.0;
    let width = ui.available_width().max(60.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, row_height), Sense::click());

    let is_selected = !node.is_dir() && open_file.is_some_and(|p| p == node.path);

    let bg = if is_selected {
        palette.bg_selected
    } else if response.is_pointer_button_down_on() {
        palette.bg_active
    } else if response.hovered() {
        palette.bg_hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, radius::SMALL, bg);

    let text_color = if is_selected {
        palette.accent
    } else if response.hovered() || node.is_dir() {
        palette.text_primary
    } else {
        palette.text_secondary
    };

    let icon_color = if is_selected {
        palette.accent
    } else if node.is_dir() {
        palette.text_secondary
    } else {
        palette.text_muted
    };

    let mut x = rect.left() + 6.0 + indent;
    let cy = rect.center().y;

    // Chevron slot (14px wide so files align neatly with sibling folder labels)
    if node.is_dir() {
        let chevron = if node.expanded {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        let chevron_rect = Rect::from_center_size(egui::pos2(x + 7.0, cy), Vec2::splat(13.0));
        chevron
            .image(13.0, palette.text_muted)
            .paint_at(ui, chevron_rect);
    }
    x += 17.0;

    // Entry icon
    let icon = if node.is_dir() {
        if node.expanded {
            Icon::FolderOpen
        } else {
            Icon::Folder
        }
    } else {
        Icon::FileText
    };
    let icon_rect = Rect::from_center_size(egui::pos2(x + 7.0, cy), Vec2::splat(14.0));
    icon.image(14.0, icon_color).paint_at(ui, icon_rect);
    x += 20.0;

    // Truncated label
    let max_text_w = (rect.right() - x - 6.0).max(10.0);
    let mut job = egui::text::LayoutJob::simple_singleline(
        node.name.clone(),
        egui::FontId::proportional(13.0),
        text_color,
    );
    job.wrap.max_width = max_text_w;
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        egui::pos2(x, cy - galley.size().y * 0.5),
        galley,
        text_color,
    );

    let clicked = response
        .on_hover_text(node.path.display().to_string())
        .clicked();
    if clicked {
        if node.is_dir() {
            *action = Some(SidebarAction::ToggleDir(node.path.clone()));
        } else {
            *action = Some(SidebarAction::OpenFile(node.path.clone()));
        }
    }

    if node.is_dir()
        && node.expanded
        && let Some(children) = node.children.as_ref()
    {
        if children.is_empty() {
            empty_folder_label(ui, palette, depth + 1);
        } else {
            for child in children {
                draw_node(ui, palette, child, depth + 1, open_file, action);
            }
        }
    }
}

fn empty_folder_label(ui: &mut Ui, palette: &ThemePalette, depth: usize) {
    ui.horizontal(|ui| {
        ui.add_space(24.0 + depth as f32 * 14.0);
        ui.label(
            RichText::new("No Markdown files")
                .size(12.0)
                .italics()
                .color(palette.text_muted),
        );
    });
}
