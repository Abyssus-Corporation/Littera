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
        Quit,
        QuitCompletely
    ]
);

/// Key context of the root view; bindings in `app::keybindings` target it.
pub const ROOT_CONTEXT: &str = "Root";
