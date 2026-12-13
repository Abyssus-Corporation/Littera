//! Native window tweaks that GPUI does not expose. Each OS gets its own file.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_notify;
#[cfg(target_os = "windows")]
mod windows;

/// How this process should start.
pub enum Launch {
    /// Run the app. The receiver, where there is one, yields when a later launch asks
    /// for the window.
    First(Option<async_channel::Receiver<()>>),
    /// Another copy is running and has been told; exit.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    Duplicate,
}

/// Keeps a single copy running. macOS already does this for app bundles.
pub fn claim_instance(show_other: bool) -> Launch {
    #[cfg(target_os = "windows")]
    return windows::claim_instance(show_other);
    #[cfg(not(target_os = "windows"))]
    {
        let _ = show_other;
        Launch::First(None)
    }
}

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
    #[cfg(not(target_os = "macos"))]
    {
        cx.show_system_notification(notification);
        #[cfg(target_os = "windows")]
        if sound {
            windows::chime();
        }
        #[cfg(not(target_os = "windows"))]
        let _ = sound;
    }
}
