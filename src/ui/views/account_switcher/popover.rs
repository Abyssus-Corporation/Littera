use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, RenderOnce, Window, div, ease_out_quint, prelude::*,
    px,
};

use super::AccountMenu;
use crate::ui::{components::sidebar::Sidebar, handler::Handler, theme::PANEL_INSET};

/// Places the account menu above the sidebar footer, over a click-away backdrop.
/// Must be a child of the full-window root.
#[derive(IntoElement)]
pub struct AccountPopover {
    menu: AccountMenu,
    /// Restarts the entrance animation.
    epoch: usize,
    on_dismiss: Handler,
}

impl AccountPopover {
    /// Sidebar border plus its inner padding.
    const SIDE: f32 = 1.0 + 8.0;
    /// Height of the trigger row and its bottom padding, plus a small gap.
    const ABOVE_TRIGGER: f32 = 8.0 + 44.0 + 4.0;

    pub fn new(menu: AccountMenu, epoch: usize, on_dismiss: Handler) -> Self {
        Self {
            menu,
            epoch,
            on_dismiss,
        }
    }
}

impl RenderOnce for AccountPopover {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let on_dismiss = self.on_dismiss;
        let bottom = PANEL_INSET + 1.0 + Self::ABOVE_TRIGGER;

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .id("account-backdrop")
                    .absolute()
                    .size_full()
                    .occlude()
                    .on_click(move |_, window, cx| on_dismiss(window, cx)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(PANEL_INSET + Self::SIDE))
                    .bottom(px(bottom))
                    .w(px(Sidebar::WIDTH - 2.0 * Self::SIDE))
                    .child(self.menu)
                    .with_animation(
                        ElementId::named_usize("account-menu", self.epoch),
                        Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
                        // Fades in while rising from the trigger.
                        move |el, delta| el.opacity(delta).bottom(px(bottom - 8.0 * (1.0 - delta))),
                    ),
            )
    }
}
