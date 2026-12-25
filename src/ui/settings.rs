use std::path::Path;

use egui::{
    Align, Button, Color32, Context, Frame, Id, Key, Layout, Margin, Modal, RichText, Slider,
    Stroke, Vec2,
};

use crate::config::{DEFAULT_FONT_SIZE, MAX_FONT_SIZE, MIN_FONT_SIZE, Settings};
use crate::theme::{ThemePalette, radius};
use crate::ui::icons::{Icon, icon_button};

/// Result returned from showing the Settings modal for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsOutcome {
    pub should_close: bool,
    pub should_persist: bool,
}

/// Renders the calm Settings modal with a live editor font size slider (10–32 px).
pub fn show(
    ctx: &Context,
    palette: &ThemePalette,
    settings: &mut Settings,
    config_path: Option<&Path>,
) -> SettingsOutcome {
    let mut outcome = SettingsOutcome::default();

    let modal_frame = Frame::NONE
        .fill(palette.bg_surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(radius::LARGE)
        .inner_margin(Margin::same(20));

    let response = Modal::new(Id::unique("settings_modal"))
        .frame(modal_frame)
        .backdrop_color(Color32::from_black_alpha(110))
        .show(ctx, |ui| {
            ui.set_width(390.0);

            // Header
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Settings")
                        .size(17.0)
                        .strong()
                        .color(palette.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, Icon::Close, 14.0, palette, false, "Close (Esc)").clicked() {
                        outcome.should_close = true;
                    }
                });
            });

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(14.0);

            // Editor font size section
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Editor font size")
                        .size(13.5)
                        .color(palette.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} px", settings.font_size.round() as u32))
                            .size(13.0)
                            .color(palette.accent),
                    );
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let slider_w = (ui.available_width() - 68.0).max(160.0);
                ui.spacing_mut().slider_width = slider_w;
                let mut size = settings.font_size;
                let slider_resp = ui.add(
                    Slider::new(&mut size, MIN_FONT_SIZE..=MAX_FONT_SIZE)
                        .step_by(1.0)
                        .show_value(false),
                );
                if slider_resp.changed() {
                    settings.set_font_size(size);
                }
                if slider_resp.drag_stopped() || (slider_resp.changed() && !slider_resp.dragged()) {
                    outcome.should_persist = true;
                }

                let is_default = (settings.font_size - DEFAULT_FONT_SIZE).abs() < f32::EPSILON;
                let reset_btn =
                    Button::new(RichText::new("Reset").size(12.5).color(if is_default {
                        palette.text_muted
                    } else {
                        palette.text_primary
                    }))
                    .fill(palette.bg_hover)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(radius::SMALL)
                    .min_size(Vec2::new(58.0, 26.0));

                if ui
                    .add_enabled(!is_default, reset_btn)
                    .on_hover_text("Reset to 15 px (Ctrl+0)")
                    .clicked()
                {
                    settings.reset_font_size();
                    outcome.should_persist = true;
                }
            });

            ui.add_space(8.0);
            ui.label(
                RichText::new("Shortcuts: Ctrl+= larger · Ctrl+- smaller · Ctrl+0 reset")
                    .size(11.5)
                    .color(palette.text_muted),
            );

            if let Some(path) = config_path {
                ui.add_space(16.0);
                ui.label(
                    RichText::new(format!("Saved to {}", path.display()))
                        .size(11.0)
                        .color(palette.text_muted),
                );
            }
        });

    if response.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)) {
        outcome.should_close = true;
    }

    outcome
}
