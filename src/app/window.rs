use gpui::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};

/// Main window options. The macOS titlebar is transparent so content extends under the
/// traffic lights; other platforms keep their native titlebar.
pub fn main_window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);

    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some("Littera".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(22.), px(28.))),
        }),
        ..Default::default()
    }
}
