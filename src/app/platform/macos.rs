use objc2::MainThreadMarker;
use objc2_app_kit::{NSTitlebarSeparatorStyle, NSToolbar, NSView, NSWindowToolbarStyle};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// macOS 26 only gives the large (Liquid Glass) corner radius to windows that have a toolbar,
/// so attach an empty one. Our own headers are drawn under it.
pub fn apply_window_chrome(window: &gpui::Window) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    // SAFETY: GPUI's handle points at its live NSView, and we are on the main thread.
    let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
    let Some(ns_window) = view.window() else {
        return;
    };

    let toolbar = NSToolbar::new(mtm);
    ns_window.setToolbar(Some(&toolbar));
    ns_window.setToolbarStyle(NSWindowToolbarStyle::Unified);
    ns_window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
}
