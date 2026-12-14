//! The sections that only change preferences.

use std::rc::Rc;

use gpui::{AnyElement, App, Context, SharedString, Window, div, prelude::*, px};

use super::{SettingsView, widgets::{choice, row}};
use crate::{
    config::{
        autostart,
        settings::{Language, Settings, ThemeChoice},
    },
    i18n::t,
    state::{Preferences, UpdateStatus, Updater},
    ui::{
        actions::QuitCompletely,
        components::{button::Button, toggle::Toggle},
        format,
        handler::Handler,
        theme::Theme,
    },
};

const REPOSITORY: &str = "https://github.com/Abyssus-Corporation/Littera";

fn set(change: impl Fn(&mut Settings) + 'static) -> Handler {
    Rc::new(move |window, cx| {
        Preferences::change(cx, &change);
        window.refresh();
    })
}

fn switch(
    id: &'static str,
    on: bool,
    enabled: bool,
    change: fn(&mut Settings),
) -> Toggle {
    Toggle::new(id, on).on_click(enabled.then(|| set(change)))
}

impl SettingsView {
    pub(super) fn general(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let settings = Preferences::get(cx);
        let strings = t();
        let themes = [
            (ThemeChoice::System, strings.theme_system),
            (ThemeChoice::Light, strings.theme_light),
            (ThemeChoice::Dark, strings.theme_dark),
        ]
        .map(|(theme, label)| {
            (
                SharedString::from(label),
                settings.theme == theme,
                set(move |s| s.theme = theme),
            )
        });
        let languages = [
            (Language::System, strings.theme_system),
            (Language::English, "English"),
            (Language::Portuguese, "Português"),
        ]
        .map(|(language, label)| {
            (
                SharedString::from(label),
                settings.language == language,
                set(move |s| s.language = language),
            )
        });
        let can_run = autostart::available();
        vec![
            row(
                strings.theme,
                strings.theme_hint,
                choice("theme", themes.into(), cx),
                cx,
            ),
            row(
                strings.language,
                strings.language_hint,
                choice("language", languages.into(), cx),
                cx,
            ),
            row(
                strings.background,
                if can_run {
                    strings.background_hint
                } else {
                    strings.background_needs_bundle
                },
                // A development build can still switch off what a bundled one did.
                switch(
                    "background",
                    settings.background,
                    can_run || settings.background,
                    |s| s.background = !s.background,
                ),
                cx,
            ),
        ]
    }

    pub(super) fn reading(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let settings = Preferences::get(cx);
        let strings = t();
        let zoom = [
            ("−".into(), false, set(Settings::zoom_out)),
            (
                SharedString::from(format!("{}%", (settings.zoom * 100.0).round())),
                true,
                set(|s| s.zoom = 1.0),
            ),
            ("+".into(), false, set(Settings::zoom_in)),
        ];
        vec![
            row(
                strings.always_images,
                strings.always_images_hint,
                switch("images", settings.load_images, true, |s| {
                    s.load_images = !s.load_images
                }),
                cx,
            ),
            row(
                strings.zoom,
                strings.zoom_hint,
                choice("zoom", zoom.into(), cx),
                cx,
            ),
        ]
    }

    pub(super) fn notifications(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let settings = Preferences::get(cx);
        let strings = t();
        let on = settings.notifications;
        vec![
            row(
                strings.notifications,
                strings.notifications_hint,
                switch("notifications", on, true, |s| {
                    s.notifications = !s.notifications
                }),
                cx,
            ),
            row(
                strings.preview,
                strings.preview_hint,
                switch("preview", settings.notification_preview, on, |s| {
                    s.notification_preview = !s.notification_preview
                }),
                cx,
            ),
            row(
                strings.sound,
                strings.sound_hint,
                switch("sound", settings.notification_sound, on, |s| {
                    s.notification_sound = !s.notification_sound
                }),
                cx,
            ),
        ]
    }

    pub(super) fn shortcuts(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let strings = t();
        let muted = cx.global::<Theme>().muted_foreground;
        let key = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl+" };
        let shift = if cfg!(target_os = "macos") { "⇧⌘" } else { "Ctrl+Shift+" };
        [
            (strings.shortcut_new, format!("{key}N")),
            (strings.shortcut_send, format!("{key}Enter")),
            (strings.reply, format!("{key}R")),
            (strings.reply_all, format!("{shift}R")),
            (strings.forward, format!("{shift}F")),
            (strings.shortcut_move, "↑ ↓  ·  K J".into()),
            (strings.archive_action, "E".into()),
            (strings.trash_action, "Delete".into()),
            (strings.mark_unread, "U".into()),
            (strings.star, "S".into()),
            (strings.shortcut_select, format!("{key}click  ·  Shift+click")),
            (strings.shortcut_search, format!("/  ·  {key}F")),
            (strings.shortcut_sidebar, format!("{key}B")),
            (strings.shortcut_expand, format!("{shift}E")),
            (strings.shortcut_zoom, format!("{key}+  {key}−  {key}0")),
            (strings.shortcut_close, "Esc".into()),
        ]
        .into_iter()
        .map(|(action, keys)| {
            div()
                .flex()
                .flex_none()
                .justify_between()
                .py_1()
                .text_size(px(12.))
                .child(action)
                .child(div().text_color(muted).child(keys))
                .into_any_element()
        })
        .collect()
    }

    pub(super) fn storage(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let strings = t();
        let size = self.cache_size.map_or_else(
            || strings.loading.to_string(),
            |bytes| format::size(bytes as usize),
        );
        let view = cx.entity();
        let clear: Handler = Rc::new(move |_: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.state.update(cx, |state, _| state.clear_cache());
                this.cache_size = Some(0);
                cx.notify();
            })
        });
        vec![row(
            strings.cache,
            format!("{size} · {}", strings.cache_hint),
            Button::new(strings.clear_cache, clear),
            cx,
        )]
    }

    pub(super) fn about(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let settings = Preferences::get(cx);
        let strings = t();
        let status = Updater::status(cx);
        let hint = match &status {
            UpdateStatus::Idle => strings.license_line.to_string(),
            UpdateStatus::Checking => strings.checking.to_string(),
            UpdateStatus::UpToDate => strings.up_to_date.to_string(),
            UpdateStatus::Downloading(version) => (strings.downloading)(version),
            UpdateStatus::Ready(version) => (strings.update_ready)(version),
            UpdateStatus::Available(version) => (strings.update_available)(version),
            UpdateStatus::Failed(error) => format!("{} ({error})", strings.update_failed),
        };
        let update = if matches!(status, UpdateStatus::Ready(_)) {
            Button::new(
                strings.restart,
                Rc::new(|_: &mut Window, cx: &mut App| Updater::restart(cx)),
            )
            .primary()
        } else {
            Button::new(
                strings.check_updates,
                Rc::new(|_: &mut Window, cx: &mut App| Updater::check(cx)),
            )
        };
        let version: &'static str = concat!("Littera ", env!("CARGO_PKG_VERSION"));
        vec![
            row(version, hint, update, cx),
            row(
                strings.auto_update,
                "github.com",
                switch("auto-update", settings.auto_update, true, |s| {
                    s.auto_update = !s.auto_update
                }),
                cx,
            ),
            row(
                strings.source_code,
                REPOSITORY,
                Button::new(
                    "GitHub",
                    Rc::new(|_: &mut Window, cx: &mut App| cx.open_url(REPOSITORY)),
                ),
                cx,
            ),
            div()
                .pt_3()
                .flex()
                .child(Button::new(
                    strings.quit,
                    Rc::new(|window: &mut Window, cx: &mut App| {
                        window.dispatch_action(Box::new(QuitCompletely), cx)
                    }),
                ))
                .into_any_element(),
        ]
    }
}
