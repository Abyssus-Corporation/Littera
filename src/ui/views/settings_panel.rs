//! Preferences, as a panel over the window.

use std::rc::Rc;

use gpui::{App, FontWeight, RenderOnce, Window, div, prelude::*, px};

use crate::{
    config::{autostart, settings::Settings},
    i18n::t,
    state::Preferences,
    ui::{
        actions::QuitCompletely,
        components::{button::Button, menu::menu_surface, toggle::Toggle},
        handler::Handler,
        theme::Theme,
    },
};

#[derive(IntoElement)]
pub struct SettingsPanel {
    on_dismiss: Handler,
}

impl SettingsPanel {
    pub fn new(on_dismiss: Handler) -> Self {
        Self { on_dismiss }
    }
}

fn flip(change: fn(&mut Settings)) -> Handler {
    Rc::new(move |window, cx| {
        Preferences::change(cx, change);
        window.refresh();
    })
}

fn row(title: &'static str, hint: &'static str, toggle: Toggle, cx: &App) -> impl IntoElement {
    let muted = cx.global::<Theme>().muted_foreground;
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .py_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_size(px(13.)).child(title))
                .child(div().text_size(px(11.)).text_color(muted).child(hint)),
        )
        .child(toggle)
}

impl RenderOnce for SettingsPanel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let settings = Preferences::get(cx);
        let strings = t();
        let can_run = autostart::available();

        let notify = Toggle::new("notifications", settings.notifications)
            .on_click(Some(flip(|s| s.notifications = !s.notifications)));
        let preview = Toggle::new("preview", settings.notification_preview).on_click(
            settings
                .notifications
                .then(|| flip(|s| s.notification_preview = !s.notification_preview)),
        );
        // Windows toasts always use the system sound.
        let sound = cfg!(target_os = "macos").then(|| {
            let toggle = Toggle::new("sound", settings.notification_sound).on_click(
                settings
                    .notifications
                    .then(|| flip(|s| s.notification_sound = !s.notification_sound)),
            );
            row(strings.sound, strings.sound_hint, toggle, cx).into_any_element()
        });
        // A development build can still switch off what a bundled one switched on.
        let background = Toggle::new("background", settings.background).on_click(
            (can_run || settings.background).then(|| flip(|s| s.background = !s.background)),
        );
        let background_hint = if can_run {
            strings.background_hint
        } else {
            strings.background_needs_bundle
        };

        let panel = menu_surface(cx)
            .w(px(400.))
            .p_4()
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(strings.settings),
            )
            .child(row(
                strings.notifications,
                strings.notifications_hint,
                notify,
                cx,
            ))
            .child(row(strings.preview, strings.preview_hint, preview, cx))
            .children(sound)
            .child(row(strings.background, background_hint, background, cx))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .pt_2()
                    .child(Button::new(
                        strings.quit,
                        Rc::new(|window: &mut Window, cx: &mut App| {
                            window.dispatch_action(Box::new(QuitCompletely), cx)
                        }),
                    ))
                    .child(Button::new(strings.done, self.on_dismiss.clone()).primary()),
            );

        let on_dismiss = self.on_dismiss;
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("settings-backdrop")
                    .absolute()
                    .size_full()
                    .occlude()
                    .on_click(move |_, window, cx| on_dismiss(window, cx)),
            )
            .child(panel)
    }
}
