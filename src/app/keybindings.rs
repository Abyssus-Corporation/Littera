use gpui::{App, KeyBinding};

use crate::ui::{
    actions::{
        CloseReader, CopySelection, Quit, ROOT_CONTEXT, ToggleExpanded, ToggleSidebar, ZoomIn, ZoomOut,
        ZoomReset,
    },
    components::text_input,
};

/// Cmd on macOS, Ctrl on Windows/Linux.
macro_rules! shortcut {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}

pub fn register(cx: &mut App) {
    text_input::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new(shortcut!("q"), Quit, None),
        KeyBinding::new("escape", CloseReader, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("c"), CopySelection, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("b"), ToggleSidebar, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("shift-f"), ToggleExpanded, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("="), ZoomIn, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("+"), ZoomIn, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("-"), ZoomOut, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("0"), ZoomReset, Some(ROOT_CONTEXT)),
    ]);
}
