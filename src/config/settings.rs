//! Preferences that outlive the app, as JSON in the config directory.

use std::{fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use super::paths::config_dir;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    System,
    English,
    Portuguese,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Reading zoom; 1.0 is 100%.
    pub zoom: f32,
    pub notifications: bool,
    /// Sender and subject in notifications.
    pub notification_preview: bool,
    /// macOS only: Windows toasts always use the system sound.
    pub notification_sound: bool,
    /// Keep checking for mail with the app closed, starting at login.
    pub background: bool,
    pub theme: ThemeChoice,
    pub language: Language,
    /// Fetch remote images (and with them tracking pixels) without asking.
    pub load_images: bool,
    /// How long a sent message waits, so it can be called back.
    pub undo_seconds: u8,
    /// Download new versions from GitHub as they are released.
    pub auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            notifications: true,
            notification_preview: true,
            notification_sound: true,
            // Adds a login item, so only when asked for.
            background: false,
            auto_update: true,
            theme: ThemeChoice::System,
            language: Language::System,
            load_images: false,
            undo_seconds: 5,
        }
    }
}

const ZOOM_STEPS: [f32; 12] = [
    0.5, 0.67, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

impl Settings {
    pub fn zoom_in(&mut self) {
        let next = ZOOM_STEPS.iter().find(|&&step| step > self.zoom + 0.001);
        self.zoom = next.copied().unwrap_or(ZOOM_STEPS[ZOOM_STEPS.len() - 1]);
    }

    pub fn zoom_out(&mut self) {
        let next = ZOOM_STEPS.iter().rev().find(|&&step| step < self.zoom - 0.001);
        self.zoom = next.copied().unwrap_or(ZOOM_STEPS[0]);
    }
}

fn file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.json"))
}

/// Missing or unreadable settings fall back to the defaults.
pub fn load() -> Settings {
    let mut settings: Settings = file()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    // The file can be edited by hand.
    settings.zoom = settings.zoom.clamp(ZOOM_STEPS[0], ZOOM_STEPS[ZOOM_STEPS.len() - 1]);
    settings
}

pub fn save(settings: Settings) -> io::Result<()> {
    let path = file().ok_or_else(|| io::Error::other("no config directory"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, serde_json::to_vec_pretty(&settings)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_walks_the_steps_and_stops_at_the_ends() {
        let mut settings = Settings::default();
        settings.zoom_in();
        assert_eq!(settings.zoom, 1.1);
        settings.zoom_out();
        settings.zoom_out();
        assert_eq!(settings.zoom, 0.9);
        for _ in 0..20 {
            settings.zoom_in();
        }
        assert_eq!(settings.zoom, 3.0);
    }
}
