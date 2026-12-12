use gpui::{App, RenderOnce, Window, prelude::*};

use super::{MessageList, Reader};
use crate::ui::components::{panel::panel, reveal::Reveal};

/// One surface holding the message list and, to its right, the reader.
#[derive(IntoElement)]
pub struct Inbox {
    list: MessageList,
    reader: Reader,
    reader_open: bool,
    reader_epoch: usize,
    reader_width: f32,
    /// The reader takes the list's place.
    expanded: bool,
}

impl Inbox {
    pub fn new(
        list: MessageList,
        reader: Reader,
        reader_open: bool,
        reader_epoch: usize,
        reader_width: f32,
    ) -> Self {
        Self {
            list,
            reader,
            reader_open,
            reader_epoch,
            reader_width,
            expanded: false,
        }
    }
}

impl Inbox {
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
}

impl RenderOnce for Inbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        panel(cx)
            .flex_row()
            .flex_1()
            .min_w_0()
            .h_full()
            .when(!self.expanded, |inbox| inbox.child(self.list))
            .child(
                Reveal::new("reader", self.reader_open, self.reader_epoch, self.reader_width)
                    .gap(0.0)
                    .child(self.reader),
            )
    }
}
