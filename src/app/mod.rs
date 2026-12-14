mod controller;
mod keybindings;
mod platform;
mod window;

use gpui::{ActivationPolicy, App};
use gpui_platform::application;

use crate::{
    i18n,
    config::{autostart::BACKGROUND_FLAG, settings},
    state::{Preferences, Updater},
    ui::{actions::{Quit, QuitCompletely}, icons::Assets, theme::Theme},
};

pub fn run() {
    let background = std::env::args().any(|arg| arg == BACKGROUND_FLAG);
    let platform::Launch::First(show_requests) = platform::claim_instance(!background) else {
        return;
    };
    let application = application().with_assets(Assets);
    // Opening the app again while it runs in the background.
    application.on_reopen(|cx| controller::show(None, cx));

    application.run(move |cx: &mut App| {
        cx.set_app_identity("com.abyssus.littera", "Littera");
        let settings = settings::load();
        i18n::set_language(settings.language);
        cx.set_global(Theme::resolve(settings.theme, cx.window_appearance()));
        cx.set_global(Preferences(settings));
        keybindings::register(cx);
        cx.on_action(|_: &Quit, cx| controller::quit(cx));
        cx.on_action(|_: &QuitCompletely, cx| cx.quit());

        controller::start(cx);
        Updater::start(cx);
        // Left behind by the last update on Windows.
        #[cfg(target_os = "windows")]
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(exe.with_extension("old.exe"));
        }
        if let Some(requests) = show_requests {
            cx.spawn(async move |cx| {
                while requests.recv().await.is_ok() {
                    cx.update(|cx| controller::show(None, cx));
                }
            })
            .detach();
        }
        if background {
            cx.set_activation_policy(ActivationPolicy::Accessory);
        } else {
            controller::show(None, cx);
        }
    });
}
