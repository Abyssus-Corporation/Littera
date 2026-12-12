//! Draws the line, selection and caret, scrolling horizontally to keep the caret visible.

use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, LayoutId, PaintQuad, Pixels, ShapedLine, Style, TextAlign, TextRun,
    UnderlineStyle, Window, fill, point, px, relative, size,
};

use super::TextInput;
use crate::ui::theme::Theme;

pub(super) struct TextElement {
    input: Entity<TextInput>,
}

impl TextElement {
    pub(super) fn new(input: Entity<TextInput>) -> Self {
        Self { input }
    }
}

pub(super) struct PrepaintState {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
    scroll: Pixels,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> PrepaintState {
        let theme = cx.global::<Theme>();
        let (muted, accent) = (theme.muted_foreground, theme.accent);
        let input = self.input.read(cx);
        let style = window.text_style();

        let empty = input.content.is_empty();
        let text = if empty {
            input.placeholder.clone()
        } else {
            input.display_text()
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: if empty { muted.into() } else { style.color },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        // Text still being composed by an input method is underlined.
        let runs = match input.marked_range.as_ref() {
            Some(marked) if !empty => {
                let (start, end) = (
                    input.display_offset(marked.start),
                    input.display_offset(marked.end),
                );
                vec![
                    TextRun {
                        len: start,
                        ..run.clone()
                    },
                    TextRun {
                        len: end - start,
                        underline: Some(UnderlineStyle {
                            color: Some(run.color),
                            thickness: px(1.),
                            wavy: false,
                        }),
                        ..run.clone()
                    },
                    TextRun {
                        len: text.len() - end,
                        ..run
                    },
                ]
                .into_iter()
                .filter(|run| run.len > 0)
                .collect()
            }
            _ => vec![run],
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(text, font_size, &runs, None);

        let x = |offset| {
            if empty {
                px(0.)
            } else {
                line.x_for_index(input.display_offset(offset))
            }
        };
        let cursor_x = x(input.cursor_offset());
        let scroll = (cursor_x + px(2.) - bounds.size.width).max(px(0.));
        let left = bounds.left() - scroll;

        let selected = input.selected_range.clone();
        let (selection, cursor) = if selected.is_empty() {
            let caret = Bounds::new(
                point(left + cursor_x, bounds.top()),
                size(px(1.5), bounds.size.height),
            );
            (None, Some(fill(caret, accent)))
        } else {
            let area = Bounds::from_corners(
                point(left + x(selected.start), bounds.top()),
                point(left + x(selected.end), bounds.bottom()),
            );
            let mut color = accent;
            color.a = 0.3;
            (Some(fill(area, color)), None)
        };

        PrepaintState {
            line: Some(line),
            cursor,
            selection,
            scroll,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        state: &mut PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );

        let Some(line) = state.line.take() else {
            return;
        };
        let origin = point(bounds.left() - state.scroll, bounds.top());
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Some(selection) = state.selection.take() {
                window.paint_quad(selection);
            }
            line.paint(
                origin,
                window.line_height(),
                TextAlign::Left,
                None,
                window,
                cx,
            )
            .ok();
            if focus_handle.is_focused(window)
                && let Some(cursor) = state.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });

        let scroll = state.scroll;
        self.input.update(cx, |input, _| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
            input.scroll = scroll;
        });
    }
}
