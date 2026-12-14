use gpui::{App, KeyBinding};

use crate::ui::{
    actions::{
        COMPOSE_CONTEXT, CloseReader, CopySelection, Forward, NewMessage, Quit, ROOT_CONTEXT, Reply,
        ReplyAll, SendMessage, ArchiveMessage, FocusSearch, MAIL_CONTEXT, SelectNext,
        SelectPrevious, ToggleStarred, ToggleUnread, TrashMessage, ToggleExpanded, ToggleSidebar, ZoomIn, ZoomOut, ZoomReset,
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
        KeyBinding::new("down", SelectNext, Some(MAIL_CONTEXT)),
        KeyBinding::new("up", SelectPrevious, Some(MAIL_CONTEXT)),
        KeyBinding::new("j", SelectNext, Some(MAIL_CONTEXT)),
        KeyBinding::new("k", SelectPrevious, Some(MAIL_CONTEXT)),
        KeyBinding::new("e", ArchiveMessage, Some(MAIL_CONTEXT)),
        KeyBinding::new("backspace", TrashMessage, Some(MAIL_CONTEXT)),
        KeyBinding::new("delete", TrashMessage, Some(MAIL_CONTEXT)),
        KeyBinding::new("u", ToggleUnread, Some(MAIL_CONTEXT)),
        KeyBinding::new("s", ToggleStarred, Some(MAIL_CONTEXT)),
        KeyBinding::new("/", FocusSearch, Some(MAIL_CONTEXT)),
        KeyBinding::new(shortcut!("f"), FocusSearch, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("q"), Quit, None),
        KeyBinding::new("escape", CloseReader, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("c"), CopySelection, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("b"), ToggleSidebar, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("shift-e"), ToggleExpanded, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("n"), NewMessage, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("r"), Reply, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("shift-r"), ReplyAll, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("shift-f"), Forward, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("enter"), SendMessage, Some(COMPOSE_CONTEXT)),
        KeyBinding::new(shortcut!("="), ZoomIn, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("+"), ZoomIn, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("-"), ZoomOut, Some(ROOT_CONTEXT)),
        KeyBinding::new(shortcut!("0"), ZoomReset, Some(ROOT_CONTEXT)),
    ]);
}
