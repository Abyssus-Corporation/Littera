use gpui::{Global, Rgba, WindowAppearance, rgba};

use crate::config::settings::ThemeChoice;

/// App-wide design tokens. Registered as a GPUI global; read with `cx.global::<Theme>()`.
///
/// Tokens are semantic, not tied to a component: any panel, list or dialog uses the same
/// ones. All surfaces are solid; window translucency is left for a future customization pass.
pub struct Theme {
    /// Window canvas, behind everything.
    pub background: Rgba,
    /// Raised panels floating over the canvas (sidebar, cards, popovers).
    pub surface: Rgba,
    pub foreground: Rgba,
    pub muted_foreground: Rgba,
    pub accent: Rgba,
    pub border: Rgba,
    /// Row/button hover fill.
    pub hover: Rgba,
    /// Selected row fill.
    pub selection: Rgba,
}

impl Global for Theme {}

impl Theme {
    /// The chosen theme, or the one matching the system appearance.
    pub fn resolve(choice: ThemeChoice, appearance: WindowAppearance) -> Self {
        match (choice, appearance) {
            (ThemeChoice::Light, _) => Self::light(),
            (ThemeChoice::Dark, _) => Self::dark(),
            (_, WindowAppearance::Light | WindowAppearance::VibrantLight) => Self::light(),
            (_, WindowAppearance::Dark | WindowAppearance::VibrantDark) => Self::dark(),
        }
    }

    /// Warm off-white with a bronze accent.
    pub fn light() -> Self {
        Self {
            background: rgba(0xebe7dfff),
            surface: rgba(0xf8f6f1ff),
            foreground: rgba(0x1f1e1cff),
            muted_foreground: rgba(0x6f6b63ff),
            accent: rgba(0x8a6d3bff),
            border: rgba(0x1f1e1c1f),
            hover: rgba(0x1f1e1c0f),
            selection: rgba(0x1f1e1c1c),
        }
    }

    /// Graphite with a champagne accent.
    pub fn dark() -> Self {
        Self {
            background: rgba(0x161719ff),
            surface: rgba(0x232426ff),
            foreground: rgba(0xe9e6dfff),
            muted_foreground: rgba(0x9a978fff),
            accent: rgba(0xc9ad7fff),
            border: rgba(0xe9e6df1f),
            hover: rgba(0xe9e6df14),
            selection: rgba(0xe9e6df21),
        }
    }
}
