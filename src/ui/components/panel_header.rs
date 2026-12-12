use crate::ui::theme::CONTENT_EDGE;
use gpui::{AnyElement, App, ParentElement, RenderOnce, Window, WindowControlArea, div, prelude::*, px};

/// Fixed-height bar at the top of a panel. Children are spread with space between.
#[derive(IntoElement)]
pub struct PanelHeader {
    children: Vec<AnyElement>,
}

impl PanelHeader {
    pub const HEIGHT: f32 = 52.0;

    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }
}

impl ParentElement for PanelHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PanelHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(px(Self::HEIGHT))
            .pl(px(CONTENT_EDGE))
            // Icon buttons carry 6pt of their own padding around the glyph.
            .pr(px(CONTENT_EDGE - 6.))
            .window_control_area(WindowControlArea::Drag)
            .children(self.children)
    }
}
