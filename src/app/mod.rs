mod keybindings;
mod platform;
mod window;

use gpui::{App, prelude::*};
use gpui_platform::application;

use crate::ui::{icons::Assets, theme::Theme, views::RootView};

pub fn run() {
    application().with_assets(Assets).run(|cx: &mut App| {
        cx.set_global(Theme::for_appearance(cx.window_appearance()));
        keybindings::register(cx);

        cx.open_window(window::main_window_options(cx), |window, cx| {
            // Follow the system light/dark setting while the app is running.
            window
                .observe_window_appearance(|window, cx| {
                    cx.set_global(Theme::for_appearance(window.appearance()));
                    window.refresh();
                })
                .detach();

            platform::apply_window_chrome(window);

            cx.new(|cx| RootView::new(window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
