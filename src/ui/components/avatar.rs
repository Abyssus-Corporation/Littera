use gpui::{App, FontWeight, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::ui::theme::Theme;

/// Round avatar showing up to two initials.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    size: f32,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            size: 32.0,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn initials(&self) -> String {
        self.name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect()
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let initials = self.initials();

        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .rounded_full()
            .bg(theme.selection)
            .text_color(theme.muted_foreground)
            .text_size(px(self.size * 0.38))
            .font_weight(FontWeight::MEDIUM)
            .child(initials)
    }
}
