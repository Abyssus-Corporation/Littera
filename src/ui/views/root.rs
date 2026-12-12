use std::rc::Rc;

use gpui::{Context, FocusHandle, Focusable, Window, div, prelude::*};

use crate::{
    mail::{models::Message, sample::sample_messages},
    ui::{
        actions::{CloseReader, ROOT_CONTEXT, ToggleSidebar},
        components::{reveal::Reveal, sidebar::Sidebar},
        handler::Handler,
        theme::Theme,
        views::{
            Inbox, MailboxSidebar, MessageList, Reader,
            reader::HtmlCache,
            message_list::SelectHandler,
        },
    },
};

/// Window root: the floating sidebar and the inbox panel (message list + reader).
///
/// `*_epoch` counters restart the open/close animation of the matching column: 0 means
/// "never toggled" (no animation on startup).
pub struct RootView {
    messages: Vec<Message>,
    /// Message highlighted in the list; `None` when the reader is closed.
    selected: Option<u32>,
    /// Message shown by the reader. Kept after closing so the content stays during the slide-out.
    reader_message: Option<u32>,
    reader_open: bool,
    reader_epoch: usize,
    sidebar_open: bool,
    sidebar_epoch: usize,
    focus_handle: FocusHandle,
    html_cache: HtmlCache,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);

        Self {
            messages: sample_messages(),
            selected: None,
            reader_message: None,
            reader_open: false,
            reader_epoch: 0,
            sidebar_open: true,
            sidebar_epoch: 0,
            focus_handle,
            html_cache: HtmlCache::default(),
        }
    }

    fn open_message(&mut self, id: u32, cx: &mut Context<Self>) {
        self.selected = Some(id);
        self.reader_message = Some(id);
        if !self.reader_open {
            self.reader_open = true;
            self.reader_epoch += 1;
        }
        cx.notify();
    }

    fn close_reader(&mut self, cx: &mut Context<Self>) {
        if self.reader_open {
            self.reader_open = false;
            self.selected = None;
            self.reader_epoch += 1;
            cx.notify();
        }
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        self.sidebar_epoch += 1;
        cx.notify();
    }
}

impl Focusable for RootView {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let on_toggle_sidebar: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.toggle_sidebar(cx)))
        };
        let on_close: Handler = {
            let view = view.clone();
            Rc::new(move |_, cx| view.update(cx, |this, cx| this.close_reader(cx)))
        };
        let on_select: SelectHandler = {
            let view = view.clone();
            Rc::new(move |id, _, cx| view.update(cx, |this, cx| this.open_message(id, cx)))
        };

        // Reader width is the room left once the list has its minimum width.
        // Window padding, sidebar gap and the inbox panel border.
        let spacing = 8.0 * 2.0 + 8.0 + 2.0;
        let reader_width = (f32::from(window.viewport_size().width)
            - spacing
            - Sidebar::WIDTH
            - MessageList::MIN_WIDTH)
            .max(320.0);

        let reader_message = self
            .reader_message
            .and_then(|id| self.messages.iter().find(|m| m.id == id))
            .cloned();

        let list = MessageList::new("Inbox", self.messages.clone(), self.selected, on_select);
        let list = if self.sidebar_open {
            list
        } else {
            list.on_show_sidebar(on_toggle_sidebar.clone())
        };

        let html = self.html_cache.get(
            reader_message.as_ref(),
            Reader::body_width(reader_width),
            |view: &mut Self| &mut view.html_cache,
            window,
            cx,
        );

        let theme = cx.global::<Theme>();

        div()
            .flex()
            .size_full()
            .p_2()
            .bg(theme.background)
            .text_color(theme.foreground)
            .track_focus(&self.focus_handle)
            .key_context(ROOT_CONTEXT)
            .on_action(cx.listener(|this, _: &CloseReader, _, cx| this.close_reader(cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .child(
                Reveal::new("sidebar", self.sidebar_open, self.sidebar_epoch, Sidebar::WIDTH)
                    .gap_after()
                    .child(MailboxSidebar::new(on_toggle_sidebar)),
            )
            .child(Inbox::new(
                list,
                Reader::new(reader_message, reader_width, on_close).html(html),
                self.reader_open,
                self.reader_epoch,
                reader_width,
            ))
    }
}
