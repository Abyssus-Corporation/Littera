//! Corner radii, kept concentric: inner radius = outer radius - inset.

/// Gap between the window edge and the floating panels.
pub const PANEL_INSET: f32 = 8.0;

/// macOS 26 toolbar windows have a ~26pt radius; elsewhere corners are much tighter.
pub const PANEL_RADIUS: f32 = if cfg!(target_os = "macos") {
    26.0 - PANEL_INSET
} else {
    12.0
};

/// Vertical axis, measured from a panel's edge, where leading content starts: titles, icons,
/// the unread dot and the search glyph. Built as an 8pt list padding + 10pt row padding.
pub const CONTENT_EDGE: f32 = 18.0;

/// Rows sitting inside a panel.
pub const ROW_RADIUS: f32 = 10.0;
