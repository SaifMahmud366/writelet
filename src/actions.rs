use egui::{Context, Key, KeyboardShortcut, Modifiers};

/// Active central view mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    #[default]
    Editor,
    Preview,
}

impl ViewMode {
    pub fn toggled(self) -> Self {
        match self {
            Self::Editor => Self::Preview,
            Self::Preview => Self::Editor,
        }
    }
}

/// High-level commands triggered by menus, buttons, or keyboard shortcuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppAction {
    ToggleViewMode,
    ToggleSidebar,
    ToggleSettings,
}

/// Keyboard shortcut to toggle between Editor and Preview.
pub const SHORTCUT_TOGGLE_VIEW: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::E);

/// Polls global shortcuts that are active in the current phase.
pub fn poll_shortcuts(ctx: &Context) -> Vec<AppAction> {
    let mut actions = Vec::new();
    ctx.input_mut(|input| {
        if input.consume_shortcut(&SHORTCUT_TOGGLE_VIEW) {
            actions.push(AppAction::ToggleViewMode);
        }
    });
    actions
}
