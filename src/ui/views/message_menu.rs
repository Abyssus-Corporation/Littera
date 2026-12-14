//! The context menu of a message.

use gpui::{App, Pixels, Point, RenderOnce, SharedString, Window, div, point, prelude::*, px, svg};

use crate::ui::{
    components::menu::{MenuItem, menu_separator, menu_surface},
    handler::Handler,
    icons::Icon,
    theme::Theme,
};

pub enum Entry {
    Item(Icon, SharedString, Handler),
    Separator,
}

#[derive(IntoElement)]
pub struct MessageMenu {
    at: Point<Pixels>,
    entries: Vec<Entry>,
    on_dismiss: Handler,
}

impl MessageMenu {
    const WIDTH: f32 = 240.0;

    pub fn new(at: Point<Pixels>, entries: Vec<Entry>, on_dismiss: Handler) -> Self {
        Self {
            at,
            entries,
            on_dismiss,
        }
    }
}

impl RenderOnce for MessageMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.global::<Theme>().muted_foreground;
        let viewport = window.viewport_size();
        // Kept inside the window; long folder lists scroll.
        let height = (self.entries.len() as f32 * 30.0 + 12.0)
            .min(f32::from(viewport.height) - 24.0);
        let at = point(
            self.at.x.min(viewport.width - px(Self::WIDTH + 8.0)),
            self.at.y.min(viewport.height - px(height + 8.0)),
        );
        let items = self.entries.into_iter().enumerate().map(|(index, entry)| match entry {
            Entry::Separator => menu_separator(cx).into_any_element(),
            Entry::Item(icon, label, handler) => MenuItem::new(
                format!("message-menu-{index}"),
                svg()
                    .path(icon.asset_path())
                    .size(px(14.))
                    .text_color(muted),
                label,
                handler,
            )
            .into_any_element(),
        });
        let items: Vec<_> = items.collect();
        let on_dismiss = self.on_dismiss;

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .id("message-menu-backdrop")
                    .absolute()
                    .size_full()
                    .occlude()
                    .on_click(move |_, window, cx| on_dismiss(window, cx)),
            )
            .child(
                menu_surface(cx)
                    .id("message-menu")
                    .absolute()
                    .left(at.x)
                    .top(at.y)
                    .w(px(Self::WIDTH))
                    .max_h(px(height))
                    .overflow_y_scroll()
                    .children(items),
            )
    }
}
