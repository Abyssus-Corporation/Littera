use gpui::{Div, Entity, FontWeight, div, prelude::*, px};

use crate::ui::components::text_input::TextInput;

/// A labelled input.
pub fn field(label: &'static str, input: &Entity<TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
        .child(input.clone())
}
