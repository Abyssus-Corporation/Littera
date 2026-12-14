//! The multi-line form of the field: wrapped text filling its parent, scrolled to keep
//! the caret in view.

use std::ops::Range;

use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, LayoutId, PaintQuad, Pixels, Point, SharedString, Style, TextAlign,
    TextRun, Window, WrappedLine, fill, point, px, relative, size,
};

use super::TextInput;
use crate::ui::theme::Theme;

/// The wrapped paragraphs of the last frame, to map between offsets and positions.
#[derive(Default)]
pub(super) struct AreaLayout {
    /// Byte offset where each paragraph starts, its layout and its top.
    lines: Vec<(usize, WrappedLine, Pixels)>,
    pub(super) line_height: Pixels,
}

impl AreaLayout {
    fn height(&self) -> Pixels {
        self.lines.last().map_or(px(0.), |(_, line, top)| {
            *top + line.size(self.line_height).height
        })
    }

    /// Top-left of the caret at `offset`, relative to the text.
    pub(super) fn position(&self, offset: usize) -> Point<Pixels> {
        let Some((start, line, top)) = self.lines.iter().rev().find(|(start, ..)| *start <= offset)
        else {
            return point(px(0.), px(0.));
        };
        let at = line
            .position_for_index((offset - start).min(line.len()), self.line_height)
            .unwrap_or_default();
        point(at.x, at.y + *top)
    }

    /// The offset closest to `position`.
    pub(super) fn offset(&self, position: Point<Pixels>) -> usize {
        let Some((start, line, top)) = self
            .lines
            .iter()
            .rev()
            .find(|(.., top)| *top <= position.y)
            .or_else(|| self.lines.first())
        else {
            return 0;
        };
        let local = point(position.x, (position.y - *top).max(px(0.)));
        let index = line
            .closest_index_for_position(local, self.line_height)
            .unwrap_or_else(|closest| closest);
        start + index
    }

    /// One rectangle for each visual row the range touches.
    fn rectangles(&self, range: &Range<usize>, width: Pixels) -> Vec<Bounds<Pixels>> {
        let (from, to) = (self.position(range.start), self.position(range.end));
        let mut rectangles = Vec::new();
        let mut y = from.y;
        while y <= to.y {
            let left = if y == from.y { from.x } else { px(0.) };
            let right = if y == to.y { to.x } else { width };
            rectangles.push(Bounds::from_corners(
                point(left, y),
                point(right, y + self.line_height),
            ));
            y += self.line_height;
        }
        rectangles
    }
}

pub(super) struct AreaElement {
    input: Entity<TextInput>,
}

impl AreaElement {
    pub(super) fn new(input: Entity<TextInput>) -> Self {
        Self { input }
    }
}

pub(super) struct AreaState {
    layout: AreaLayout,
    scroll: Pixels,
    cursor: Option<PaintQuad>,
    selection: Vec<PaintQuad>,
    placeholder: bool,
}

impl Element for AreaElement {
    type RequestLayoutState = ();
    type PrepaintState = AreaState;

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
        style.size.height = relative(1.).into();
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
    ) -> AreaState {
        let theme = cx.global::<Theme>();
        let (muted, accent) = (theme.muted_foreground, theme.accent);
        let input = self.input.read(cx);
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();

        let placeholder = input.content.is_empty();
        let text: SharedString = if placeholder {
            input.placeholder.clone()
        } else {
            input.content.clone()
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: if placeholder { muted.into() } else { style.color },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_text(text, font_size, &[run], Some(bounds.size.width), None)
            .unwrap_or_default();

        let mut layout = AreaLayout {
            lines: Vec::with_capacity(shaped.len()),
            line_height,
        };
        let (mut start, mut top) = (0, px(0.));
        for line in shaped {
            let (length, height) = (line.len(), line.size(line_height).height);
            layout.lines.push((start, line, top));
            // Past the newline that ended the paragraph.
            start += length + 1;
            top += height;
        }

        let selected = input.selected_range.clone();
        let caret = if placeholder {
            point(px(0.), px(0.))
        } else {
            layout.position(input.cursor_offset())
        };
        // Follow the caret only when it moves, so the wheel can look elsewhere.
        let mut scroll = input.scroll_y;
        if input.follow_caret {
            if caret.y < scroll {
                scroll = caret.y;
            }
            if caret.y + line_height > scroll + bounds.size.height {
                scroll = caret.y + line_height - bounds.size.height;
            }
        }
        let scroll = scroll
            .min((layout.height() - bounds.size.height).max(px(0.)))
            .max(px(0.));
        let origin = point(bounds.left(), bounds.top() - scroll);

        let selection = if selected.is_empty() {
            Vec::new()
        } else {
            let mut color = accent;
            color.a = 0.3;
            layout
                .rectangles(&selected, bounds.size.width)
                .into_iter()
                .map(|area| fill(Bounds::new(origin + area.origin, area.size), color))
                .collect()
        };
        let cursor = selected.is_empty().then(|| {
            fill(
                Bounds::new(origin + caret, size(px(1.5), line_height)),
                accent,
            )
        });

        AreaState {
            layout,
            scroll,
            cursor,
            selection,
            placeholder,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        state: &mut AreaState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let layout = std::mem::take(&mut state.layout);
        let scroll = state.scroll;
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for quad in state.selection.drain(..) {
                window.paint_quad(quad);
            }
            for (_, line, top) in &layout.lines {
                let origin = point(bounds.left(), bounds.top() + *top - scroll);
                line.paint(
                    origin,
                    layout.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
            }
            if focus_handle.is_focused(window)
                && let Some(cursor) = state.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });

        let placeholder = state.placeholder;
        self.input.update(cx, |input, _| {
            // The placeholder's layout says nothing about the empty content.
            input.area = if placeholder {
                AreaLayout {
                    lines: Vec::new(),
                    line_height: layout.line_height,
                }
            } else {
                layout
            };
            input.last_bounds = Some(bounds);
            input.scroll_y = scroll;
            input.follow_caret = false;
        });
    }
}
