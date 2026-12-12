use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub use lucide_static_svg::Icon;

/// Serves the embedded Lucide SVGs to GPUI (`svg().path(Icon::Mail.asset_path())`).
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(lucide_static_svg::asset_bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
