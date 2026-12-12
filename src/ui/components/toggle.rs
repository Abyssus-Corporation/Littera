use gpui::{App, ElementId, RenderOnce, Window, div, prelude::*, px};

use crate::ui::{handler::Handler, theme::Theme};

/// An on/off switch. Without a handler it is shown dimmed.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    on: bool,
    on_click: Option<Handler>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            on_click: None,
        }
    }

    pub fn on_click(mut self, handler: Option<Handler>) -> Self {
        self.on_click = handler;
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (accent, track, knob) = (theme.accent, theme.selection, theme.surface);

        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .w(px(34.))
            .h(px(20.))
            .p(px(2.))
            .rounded_full()
            .bg(if self.on { accent } else { track })
            .when(self.on, |el| el.justify_end())
            .when(self.on_click.is_none(), |el| el.opacity(0.4))
            .when_some(self.on_click, |el, on_click| {
                el.cursor_pointer()
                    .on_click(move |_, window, cx| on_click(window, cx))
            })
            .child(div().size(px(16.)).rounded_full().bg(knob))
    }
}
