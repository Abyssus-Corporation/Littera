//! What outlives the window: the mail connections, notifications and whether the app
//! stays running when closed.

use std::fs::File;

use gpui::{
    ActivationPolicy, App, AppContext, Entity, Global, QuitMode, SystemNotification, WindowHandle,
};

use super::{platform, window};
use crate::{
    config::{autostart, instance},
    i18n::{self, t},
    mail::models::MessageId,
    notifications,
    state::{MailState, NewMail, Preferences},
    ui::{theme::Theme, views::RootView},
};

struct Controller {
    mail: Entity<MailState>,
    window: Option<WindowHandle<RootView>>,
    opening: bool,
    /// Message to open once there is a window.
    wanted: Option<MessageId>,
    /// Held by the one copy that announces new mail.
    instance: Option<File>,
    /// As last applied, to notice changes.
    notifications: bool,
    background: bool,
}

impl Global for Controller {}

pub fn start(cx: &mut App) {
    let mail = cx.new(MailState::new);
    let preferences = Preferences::get(cx);
    cx.set_global(Controller {
        mail: mail.clone(),
        window: None,
        opening: false,
        wanted: None,
        instance: instance::claim(),
        notifications: preferences.notifications,
        background: preferences.background,
    });
    apply_quit_mode(preferences.background, cx);
    // Refreshes the login item in case the app was moved.
    if preferences.background {
        apply_autostart(true);
    }

    cx.subscribe(&mail, |_, NewMail(messages), cx| {
        let preferences = Preferences::get(cx);
        if preferences.notifications && cx.global::<Controller>().instance.is_some() {
            for notification in notifications::compose(messages, preferences.notification_preview) {
                platform::notify(notification, preferences.notification_sound, cx);
            }
        }
    })
    .detach();
    cx.on_system_notification_response(|response, cx| {
        show(notifications::message_of(&response.tag), cx)
    });
    cx.observe_global::<Preferences>(preferences_changed)
        .detach();
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.global_mut::<Controller>().window = None;
            if Preferences::get(cx).background {
                // Out of the Dock, still checking for mail.
                cx.set_activation_policy(ActivationPolicy::Accessory);
            }
        }
    })
    .detach();
}

/// Brings the window up, opening it if needed, and optionally a message in it.
pub fn show(message: Option<MessageId>, cx: &mut App) {
    cx.set_activation_policy(ActivationPolicy::Regular);
    cx.activate(true);

    let controller = cx.global_mut::<Controller>();
    if message.is_some() {
        controller.wanted = message;
    }
    // A window on its way will pick the message up.
    if controller.opening {
        return;
    }
    let open = controller.window;
    // Fails for a window that has been closed since.
    let alive = open.is_some_and(|window| {
        window
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    });
    if alive {
        show_wanted(cx);
    } else {
        open_window(cx);
    }
}

fn show_wanted(cx: &mut App) {
    let controller = cx.global_mut::<Controller>();
    let (window, wanted) = (controller.window, controller.wanted.take());
    if let (Some(window), Some(id)) = (window, wanted) {
        // The window may have just been closed.
        let _ = window.update(cx, |root, _, cx| root.show_message(id, cx));
    }
}

fn open_window(cx: &mut App) {
    cx.global_mut::<Controller>().opening = true;
    let mail = cx.global::<Controller>().mail.clone();
    let opened = cx.open_window(window::main_window_options(cx), |window, cx| {
        let choice = Preferences::get(cx).theme;
        cx.set_global(Theme::resolve(choice, window.appearance()));
        // Follow the system light/dark setting while the app is running.
        window
            .observe_window_appearance(|window, cx| {
                let choice = Preferences::get(cx).theme;
                cx.set_global(Theme::resolve(choice, window.appearance()));
                window.refresh();
            })
            .detach();

        platform::apply_window_chrome(window);

        cx.new(|cx| RootView::new(mail, window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opened.await;
        cx.update(|cx| {
            let controller = cx.global_mut::<Controller>();
            controller.opening = false;
            match opened {
                Ok(window) => controller.window = Some(window),
                Err(error) => eprintln!("could not open the window: {error}"),
            }
            show_wanted(cx);
        });
    })
    .detach();
}

/// Cmd+Q: with background checking on, only the windows go.
pub fn quit(cx: &mut App) {
    if !Preferences::get(cx).background {
        cx.quit();
        return;
    }
    for window in cx.windows() {
        let _ = window.update(cx, |_, window, _| window.remove_window());
    }
}

fn preferences_changed(cx: &mut App) {
    let now = Preferences::get(cx);
    i18n::set_language(now.language);
    cx.set_global(Theme::resolve(now.theme, cx.window_appearance()));
    cx.refresh_windows();
    let controller = cx.global_mut::<Controller>();
    let (notified, ran) = (controller.notifications, controller.background);
    (controller.notifications, controller.background) = (now.notifications, now.background);

    if now.background != ran {
        apply_quit_mode(now.background, cx);
        apply_autostart(now.background);
    }
    if now.notifications && !notified {
        // Makes the system ask for permission now rather than on the first mail.
        let confirmation = SystemNotification {
            tag: "enabled".into(),
            title: "Littera".into(),
            body: t().notifications_enabled.into(),
            actions: Vec::new(),
        };
        platform::notify(confirmation, now.notification_sound, cx);
    }
}

fn apply_quit_mode(background: bool, cx: &mut App) {
    cx.set_quit_mode(if background {
        QuitMode::Explicit
    } else {
        QuitMode::Default
    });
}

fn apply_autostart(enabled: bool) {
    // A development build must not register itself to start at login.
    if enabled && !autostart::available() {
        return;
    }
    if let Err(error) = autostart::set(enabled) {
        eprintln!("could not change the login item: {error}");
    }
}
