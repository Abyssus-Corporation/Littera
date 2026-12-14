use gpui::actions;

actions!(
    littera,
    [
        CloseReader,
        ToggleSidebar,
        ToggleExpanded,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        CopySelection,
        NewMessage,
        Reply,
        ReplyAll,
        Forward,
        SendMessage,
        SelectNext,
        SelectPrevious,
        ArchiveMessage,
        TrashMessage,
        ToggleUnread,
        ToggleStarred,
        FocusSearch,
        Quit,
        QuitCompletely
    ]
);

/// Key context of the root view; bindings in `app::keybindings` target it.
pub const ROOT_CONTEXT: &str = "Root";

/// Key context of the composer.
pub const COMPOSE_CONTEXT: &str = "Compose";

/// Added while the list, not a text field, has the focus: single keys act on mail.
pub const MAIL_CONTEXT: &str = "Mail";
