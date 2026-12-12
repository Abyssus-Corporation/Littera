use gpui::{AnyElement, App, ParentElement, RenderOnce, Window, div, prelude::*, px};

use crate::ui::components::panel::panel;

/// Floating sidebar container (shadcn `variant="floating"`): header, scrollable content, footer.
#[derive(IntoElement)]
pub struct Sidebar {
    header: Option<AnyElement>,
    content: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl Sidebar {
    pub const WIDTH: f32 = 256.0;

    pub fn new() -> Self {
        Self {
            header: None,
            content: Vec::new(),
            footer: None,
        }
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for Sidebar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        panel(cx)
            .flex_none()
            .w(px(Self::WIDTH))
            .h_full()
            .children(self.header)
            .child(
                div()
                    .id("sidebar-content")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap_3()
                    .px_2()
                    .pb_2()
                    .overflow_y_scroll()
                    .children(self.content),
            )
            .children(self.footer)
    }
}
