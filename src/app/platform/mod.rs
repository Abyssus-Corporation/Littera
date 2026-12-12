//! Native window tweaks that GPUI does not expose. Each OS gets its own file.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_notify;

/// Applies the platform's native window chrome. No-op where nothing is needed.
pub fn apply_window_chrome(window: &gpui::Window) {
    #[cfg(target_os = "macos")]
    macos::apply_window_chrome(window);
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

/// Posts a notification with the system's own sound.
pub fn notify(notification: gpui::SystemNotification, sound: bool, cx: &mut gpui::App) {
    #[cfg(target_os = "macos")]
    if crate::config::autostart::available() {
        macos_notify::post(&notification, sound);
        // With a window in front, the system shows the banner silently.
        if sound && cx.active_window().is_some() {
            macos_notify::chime();
        }
    }
    // Windows toasts already come with the default sound.
    #[cfg(not(target_os = "macos"))]
    {
        let _ = sound;
        cx.show_system_notification(notification);
    }
}
