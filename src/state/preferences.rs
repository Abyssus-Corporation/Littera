use gpui::{App, AppContext, BorrowAppContext, Global};

use crate::config::settings::{self, Settings};

/// The settings in effect, shared by the windows and the app itself.
pub struct Preferences(pub Settings);

impl Global for Preferences {}

impl Preferences {
    pub fn get(cx: &App) -> Settings {
        cx.global::<Self>().0
    }

    /// Applies a change and saves it in the background.
    pub fn change(cx: &mut App, change: impl FnOnce(&mut Settings)) {
        cx.update_global::<Self, _>(|preferences, _| change(&mut preferences.0));
        let settings = Self::get(cx);
        cx.background_spawn(async move {
            if let Err(error) = settings::save(settings) {
                eprintln!("could not save the settings: {error}");
            }
        })
        .detach();
    }
}
