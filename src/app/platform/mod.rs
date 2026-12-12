//! Native window tweaks that GPUI does not expose. Each OS gets its own file.

#[cfg(target_os = "macos")]
mod macos;

/// Applies the platform's native window chrome. No-op where nothing is needed.
pub fn apply_window_chrome(window: &gpui::Window) {
    #[cfg(target_os = "macos")]
    macos::apply_window_chrome(window);
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}
