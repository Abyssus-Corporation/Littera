//! Text field, single or multi-line, adapted from GPUI's `input` example.
//! `editing` holds the text behaviour, `element` the drawing.

mod area;
mod editing;
mod element;

use std::ops::Range;

use gpui::{
    App, Bounds, Context, CursorStyle, EventEmitter, FocusHandle, Focusable, KeyBinding,
    MouseButton, Pixels, ScrollEvent, ShapedLine, SharedString, Window, actions, div, prelude::*, px,
};

use crate::ui::theme::{ROW_RADIUS, Theme};
use area::{AreaElement, AreaLayout};
use element::TextElement;

actions!(
    text_input,
    [
        Backspace, Delete, Left, Right, SelectLeft, SelectRight, SelectAll, Home, End, Paste, Cut,
        Copy, Submit, FocusNext, FocusPrevious, Up, Down, SelectUp, SelectDown, Undo, Redo,
    ]
);

const CONTEXT: &str = "TextInput";

pub fn bind_keys(cx: &mut App) {
    /// Cmd on macOS, Ctrl elsewhere.
    macro_rules! shortcut {
        ($key:literal) => {
            if cfg!(target_os = "macos") {
                concat!("cmd-", $key)
            } else {
                concat!("ctrl-", $key)
            }
        };
    }
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("shift-enter", Submit, context),
        KeyBinding::new(shortcut!("z"), Undo, context),
        KeyBinding::new(shortcut!("shift-z"), Redo, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("enter", Submit, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
        KeyBinding::new(shortcut!("a"), SelectAll, context),
        KeyBinding::new(shortcut!("c"), Copy, context),
        KeyBinding::new(shortcut!("v"), Paste, context),
        KeyBinding::new(shortcut!("x"), Cut, context),
    ]);
}

pub enum TextInputEvent {
    /// The user edited the text.
    Changed,
    /// Enter was pressed.
    Submit,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    /// Draws bullets instead of the text and keeps it off the clipboard.
    masked: bool,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    // Saved while painting, to map mouse positions back to text.
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    scroll: Pixels,
    is_selecting: bool,
    multiline: bool,
    area: AreaLayout,
    scroll_y: Pixels,
    follow_caret: bool,
    /// Earlier texts and caret positions, and those undone.
    undo: Vec<(SharedString, Range<usize>)>,
    redo: Vec<(SharedString, Range<usize>)>,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl TextInput {
    pub fn new(placeholder: impl Into<SharedString>, tab_index: isize, cx: &mut App) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true).tab_index(tab_index),
            content: SharedString::default(),
            placeholder: placeholder.into(),
            masked: false,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            scroll: px(0.),
            is_selecting: false,
            multiline: false,
            area: AreaLayout::default(),
            scroll_y: px(0.),
            follow_caret: false,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }

    /// Several lines, filling the parent; Enter starts a new one.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    /// Puts the caret before everything, as when answering above quoted text.
    pub fn move_to_start(&mut self, cx: &mut Context<Self>) {
        self.selected_range = 0..0;
        self.follow_caret = true;
        cx.notify();
    }

    /// Replaces the text without emitting `Changed`.
    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        self.undo.clear();
        self.redo.clear();
        self.scroll_y = px(0.);
        cx.notify();
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let theme_hover = theme.hover;
        let border = if self.focus_handle.is_focused(window) {
            theme.accent
        } else {
            theme.border
        };

        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .text_size(px(13.))
            .map(|field| {
                if self.multiline {
                    field
                        .size_full()
                        .line_height(px(20.))
                        .on_scroll(cx.listener(
                            |this, event: &ScrollEvent, window, cx| {
                                let delta = event.delta.pixel_delta(window.line_height());
                                this.scroll_y -= delta.y;
                                cx.notify();
                            },
                        ))
                        .child(AreaElement::new(cx.entity()))
                } else {
                    field
                        .flex()
                        .items_center()
                        .h(px(32.))
                        .px(px(10.))
                        .rounded(px(ROW_RADIUS))
                        .border_1()
                        .border_color(border)
                        .bg(theme_hover)
                        .line_height(px(18.))
                        .child(TextElement::new(cx.entity()))
                }
            })
    }
}
