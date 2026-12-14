//! Rows and choices shared by the settings sections.

use gpui::{AnyElement, App, IntoElement, SharedString, div, prelude::*, px};

use crate::ui::{handler::Handler, theme::Theme};

/// A title, an explanation and the control it describes.
pub fn row(
    title: &'static str,
    hint: impl Into<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let muted = cx.global::<Theme>().muted_foreground;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap_4()
        .py_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_size(px(13.)).child(title))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(muted)
                        .child(hint.into()),
                ),
        )
        .child(control)
        .into_any_element()
}

/// A short set of exclusive options.
pub fn choice(
    id: &'static str,
    options: Vec<(SharedString, bool, Handler)>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.global::<Theme>();
    let (muted, foreground, hover, selection) = (
        theme.muted_foreground,
        theme.foreground,
        theme.hover,
        theme.selection,
    );
    div()
        .flex()
        .flex_none()
        .gap_1()
        .children(options.into_iter().enumerate().map(|(index, (label, on, pick))| {
            div()
                .id((id, index))
                .px(px(10.))
                .py(px(3.))
                .rounded_full()
                .text_size(px(12.))
                .cursor_pointer()
                .text_color(if on { foreground } else { muted })
                .when(on, |chip| chip.bg(selection))
                .when(!on, |chip| chip.hover(move |chip| chip.bg(hover)))
                .child(label)
                .on_click(move |_, window, cx| pick(window, cx))
        }))
}
