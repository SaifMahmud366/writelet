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
    NewFile,
    OpenFile,
    OpenFolder,
    Save,
    SaveAs,
    ToggleViewMode,
    ToggleSidebar,
    ToggleSettings,
}

pub const SHORTCUT_NEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
pub const SHORTCUT_OPEN_FILE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
pub const SHORTCUT_OPEN_FOLDER: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::O);
pub const SHORTCUT_SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
pub const SHORTCUT_SAVE_AS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);
pub const SHORTCUT_TOGGLE_VIEW: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::E);

/// Polls global keyboard shortcuts.
/// Shifted shortcuts are checked before their unshifted counterparts.
pub fn poll_shortcuts(ctx: &Context) -> Vec<AppAction> {
    let mut actions = Vec::new();
    ctx.input_mut(|input| {
        if input.consume_shortcut(&SHORTCUT_SAVE_AS) {
            actions.push(AppAction::SaveAs);
        } else if input.consume_shortcut(&SHORTCUT_SAVE) {
            actions.push(AppAction::Save);
        }

        if input.consume_shortcut(&SHORTCUT_OPEN_FOLDER) {
            actions.push(AppAction::OpenFolder);
        } else if input.consume_shortcut(&SHORTCUT_OPEN_FILE) {
            actions.push(AppAction::OpenFile);
        }

        if input.consume_shortcut(&SHORTCUT_NEW) {
            actions.push(AppAction::NewFile);
        }
        if input.consume_shortcut(&SHORTCUT_TOGGLE_VIEW) {
            actions.push(AppAction::ToggleViewMode);
        }
    });
    actions
}
