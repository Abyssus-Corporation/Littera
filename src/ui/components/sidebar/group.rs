use gpui::{AnyElement, App, ParentElement, RenderOnce, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::ui::theme::Theme;

/// A labelled section of the sidebar holding `SidebarItem`s.
#[derive(IntoElement)]
pub struct SidebarGroup {
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl SidebarGroup {
    pub fn new() -> Self {
        Self {
            label: None,
            children: Vec::new(),
        }
    }

    #[allow(dead_code)] // For the folder list, once folders come from the server.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl ParentElement for SidebarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = cx.global::<Theme>().muted_foreground;

        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .children(self.label.map(|label| {
                div()
                    .px(px(10.))
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(label)
            }))
            .children(self.children)
    }
}
