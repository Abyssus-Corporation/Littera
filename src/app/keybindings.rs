use gpui::{App, KeyBinding};

use crate::ui::actions::{CloseReader, ROOT_CONTEXT, ToggleSidebar};

/// Cmd on macOS, Ctrl on Windows/Linux.
const TOGGLE_SIDEBAR: &str = if cfg!(target_os = "macos") {
    "cmd-b"
} else {
    "ctrl-b"
};

pub fn register(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", CloseReader, Some(ROOT_CONTEXT)),
        KeyBinding::new(TOGGLE_SIDEBAR, ToggleSidebar, Some(ROOT_CONTEXT)),
    ]);
}
