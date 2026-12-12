//! Account context switch: the row at the bottom of the sidebar and the menu it opens.

mod menu;
mod popover;
mod trigger;

pub use menu::{AccountMenu, PickHandler};
pub use popover::AccountPopover;
pub use trigger::AccountTrigger;

use gpui::{App, IntoElement, div, prelude::*, px, svg};

use crate::ui::{icons::Icon, theme::Theme};

/// Round icon standing where an avatar would, for entries that are not a single account.
fn icon_badge(icon: Icon, cx: &App) -> impl IntoElement {
    let theme = cx.global::<Theme>();

    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(26.))
        .rounded_full()
        .bg(theme.selection)
        .child(
            svg()
                .path(icon.asset_path())
                .size(px(14.))
                .text_color(theme.muted_foreground),
        )
}
