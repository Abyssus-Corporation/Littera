//! Keeping the app up to date: checks GitHub, installs in the background and offers
//! to restart.

use std::time::Duration;

use gpui::{App, AppContext, Global, SystemNotification};

use super::Preferences;
use crate::{config::autostart, i18n::t, update};

const EVERY: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Clone, Debug, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Downloading(String),
    /// Installed; takes effect on restart.
    Ready(String),
    /// Newer, but this copy is not one that can replace itself.
    Available(String),
    Failed(String),
}

#[derive(Default)]
pub struct Updater(pub UpdateStatus);

impl Global for Updater {}

impl Updater {
    /// Checks now and then every few hours, unless turned off in the preferences.
    pub fn start(cx: &mut App) {
        cx.set_global(Self::default());
        cx.spawn(async move |cx| {
            loop {
                cx.update(|cx| {
                    if Preferences::get(cx).auto_update && autostart::available() {
                        Self::check(cx);
                    }
                });
                cx.background_executor().timer(EVERY).await;
            }
        })
        .detach();
    }

    pub fn status(cx: &App) -> UpdateStatus {
        cx.global::<Self>().0.clone()
    }

    fn set(status: UpdateStatus, cx: &mut App) {
        cx.global_mut::<Self>().0 = status;
        cx.refresh_windows();
    }

    pub fn check(cx: &mut App) {
        use UpdateStatus::*;
        // One at a time, and nothing left to do once installed.
        if matches!(Self::status(cx), Checking | Downloading(_) | Ready(_)) {
            return;
        }
        Self::set(Checking, cx);
        let found = cx.background_spawn(async { update::newer() });
        cx.spawn(async move |cx| {
            let release = match found.await {
                Ok(Some(release)) => release,
                Ok(None) => return cx.update(|cx| Self::set(UpToDate, cx)),
                Err(error) => return cx.update(|cx| Self::set(Failed(error), cx)),
            };
            let version = release.version.clone();
            if !autostart::available() {
                return cx.update(|cx| Self::set(Available(version), cx));
            }
            cx.update(|cx| Self::set(Downloading(version.clone()), cx));
            let installed = cx
                .background_spawn(async move {
                    let archive = update::download(&release)?;
                    update::apply(&archive).map_err(|error| error.to_string())
                })
                .await;
            cx.update(|cx| match installed {
                Ok(()) => {
                    if Preferences::get(cx).notifications {
                        cx.show_system_notification(SystemNotification {
                            tag: "update".into(),
                            title: "Littera".into(),
                            body: (t().update_ready)(&version).into(),
                            actions: Vec::new(),
                        });
                    }
                    Self::set(Ready(version), cx);
                }
                Err(error) => Self::set(Failed(error), cx),
            });
        })
        .detach();
    }

    pub fn restart(cx: &mut App) {
        match update::relaunch() {
            Ok(()) => cx.quit(),
            Err(error) => Self::set(UpdateStatus::Failed(error.to_string()), cx),
        }
    }
}
