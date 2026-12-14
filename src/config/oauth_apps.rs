//! The OAuth client identifiers Littera signs in with. Each provider requires the app's
//! owner to register one; they can be typed in the settings or baked in at build time.

use std::{fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use super::paths::config_dir;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OauthApps {
    pub google_id: String,
    /// Google gives desktop apps a secret too; it is not treated as confidential.
    pub google_secret: String,
    pub microsoft_id: String,
}

fn file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("oauth.json"))
}

pub fn load() -> OauthApps {
    let mut apps: OauthApps = file()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let built_in = |value: &mut String, default: Option<&str>| {
        if value.is_empty() {
            *value = default.unwrap_or_default().to_string();
        }
    };
    built_in(&mut apps.google_id, option_env!("LITTERA_GOOGLE_CLIENT_ID"));
    built_in(
        &mut apps.google_secret,
        option_env!("LITTERA_GOOGLE_CLIENT_SECRET"),
    );
    built_in(
        &mut apps.microsoft_id,
        option_env!("LITTERA_MICROSOFT_CLIENT_ID"),
    );
    apps
}

pub fn save(apps: &OauthApps) -> io::Result<()> {
    let path = file().ok_or_else(|| io::Error::other("no config directory"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, serde_json::to_vec_pretty(apps)?)
}
