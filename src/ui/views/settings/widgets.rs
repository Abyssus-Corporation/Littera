//! The pieces the settings pages are made of: titled groups of rows, each row a
//! setting with its control at the right or under it.

use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, SharedString, div, prelude::*, px, svg,
};

use crate::ui::{
    handler::Handler,
    icons::Icon,
    theme::{ROW_RADIUS, Theme},
};

const PAD_X: f32 = 16.;
const PAD_Y: f32 = 12.;

fn padded() -> Div {
    div().flex_none().px(px(PAD_X)).py(px(PAD_Y))
}

/// A titled group: a small header over a rounded card of rows with a hairline between them.
pub fn group(title: &'static str, rows: Vec<AnyElement>, cx: &App) -> AnyElement {
    group_with(title, None, rows, cx)
}

/// A [`group`] with something at the right of its header.
pub fn group_with(
    title: &'static str,
    action: Option<AnyElement>,
    rows: Vec<AnyElement>,
    cx: &App,
) -> AnyElement {
    let theme = cx.global::<Theme>();
    let (muted, border, surface) = (theme.muted_foreground, theme.border, theme.surface);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_2()
        .when(!title.is_empty() || action.is_some(), |group| {
            group.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(22.))
                    .px_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(title.to_uppercase()),
                    )
                    .children(action),
            )
        })
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(px(12.))
                .border_1()
                .border_color(border)
                .bg(surface)
                .children(rows.into_iter().enumerate().map(|(index, row)| {
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .when(index > 0, |row| row.border_t_1().border_color(border))
                        .child(row)
                })),
        )
        .into_any_element()
}

/// A setting with its control at the right.
pub fn row(
    title: &'static str,
    hint: impl Into<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let muted = cx.global::<Theme>().muted_foreground;
    let hint: SharedString = hint.into();
    padded()
        .min_h(px(56.))
        .flex()
        .items_center()
        .justify_between()
        .gap_6()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .when(!hint.is_empty(), |text| {
                    text.child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(muted)
                            .child(hint),
                    )
                }),
        )
        .child(div().flex_none().flex().items_center().child(control))
        .into_any_element()
}

/// Something that needs the width of the card, like a form or an editor.
pub fn block(content: impl IntoElement) -> AnyElement {
    padded().flex().flex_col().child(content).into_any_element()
}

/// A caption over an input.
pub fn field(label: &'static str, input: impl IntoElement, cx: &App) -> Div {
    let muted = cx.global::<Theme>().muted_foreground;
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted)
                .child(label),
        )
        .child(input)
}

/// A line of small print inside a card.
pub fn note(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    let muted = cx.global::<Theme>().muted_foreground;
    padded()
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(muted)
        .child(text.into())
        .into_any_element()
}

/// A quiet button for a group header: an icon and a word.
pub fn header_action(
    id: &'static str,
    icon: Icon,
    label: &'static str,
    handler: Handler,
    cx: &App,
) -> AnyElement {
    let theme = cx.global::<Theme>();
    let (muted, foreground, hover) = (theme.muted_foreground, theme.foreground, theme.hover);
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_1()
        .h(px(22.))
        .px_2()
        .rounded(px(7.))
        .text_size(px(12.))
        .text_color(muted)
        .cursor_pointer()
        .hover(move |action| action.bg(hover).text_color(foreground))
        .on_click(move |_, window, cx| handler(window, cx))
        .child(svg().path(icon.asset_path()).size(px(12.)).text_color(muted))
        .child(label)
        .into_any_element()
}

/// A keyboard key; `·` between keys reads as "or".
pub fn keys(chips: &[String], cx: &App) -> impl IntoElement {
    let theme = cx.global::<Theme>();
    let (muted, border, hover) = (theme.muted_foreground, theme.border, theme.hover);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .children(chips.iter().map(move |chip| {
            if chip == "·" {
                div().text_size(px(12.)).text_color(muted).child("or")
            } else {
                div()
                    .px(px(6.))
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(chip.clone())
            }
        }))
}

/// A short set of exclusive options, as a segmented control.
pub fn choice(
    id: &'static str,
    options: Vec<(SharedString, bool, Handler)>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.global::<Theme>();
    let (muted, foreground, hover, background, border) = (
        theme.muted_foreground,
        theme.foreground,
        theme.hover,
        theme.background,
        theme.border,
    );
    div()
        .flex()
        .flex_wrap()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(ROW_RADIUS))
        .bg(hover)
        .children(options.into_iter().enumerate().map(|(index, (label, on, pick))| {
            div()
                .id((id, index))
                .px(px(12.))
                .h(px(26.))
                .flex()
                .items_center()
                .rounded(px(ROW_RADIUS - 2.))
                .border_1()
                .border_color(gpui::transparent_black())
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .text_color(if on { foreground } else { muted })
                .when(on, |chip| chip.bg(background).border_color(border))
                .when(!on, |chip| chip.hover(move |chip| chip.text_color(foreground)))
                .child(label)
                .on_click(move |_, window, cx| pick(window, cx))
        }))
}
