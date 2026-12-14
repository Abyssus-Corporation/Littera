//! The chips that narrow the list.

use std::rc::Rc;

use gpui::{App, RenderOnce, Window, div, prelude::*, px};

use crate::{i18n::t, mail::models::Message, ui::theme::Theme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Unread,
    Starred,
    Attachments,
}

impl Filter {
    pub fn keeps(self, message: &Message) -> bool {
        match self {
            Self::All => true,
            Self::Unread => message.unread,
            Self::Starred => message.flagged,
            Self::Attachments => !message.attachments.is_empty(),
        }
    }
}

pub type FilterHandler = Rc<dyn Fn(Filter, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct FilterBar {
    current: Filter,
    on_pick: FilterHandler,
}

impl FilterBar {
    pub fn new(current: Filter, on_pick: FilterHandler) -> Self {
        Self { current, on_pick }
    }
}

impl RenderOnce for FilterBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let (muted, hover, selection, foreground) = (
            theme.muted_foreground,
            theme.hover,
            theme.selection,
            theme.foreground,
        );
        let strings = t();
        let chips = [
            (Filter::All, strings.filter_all),
            (Filter::Unread, strings.filter_unread),
            (Filter::Starred, strings.starred),
            (Filter::Attachments, strings.filter_attachments),
        ];
        div()
            .flex()
            .gap_1()
            .px_2()
            .pb_2()
            .children(chips.map(|(filter, label)| {
                let on_pick = self.on_pick.clone();
                let active = filter == self.current;
                div()
                    .id(label)
                    .px(px(10.))
                    .py(px(2.))
                    .rounded_full()
                    .text_size(px(11.))
                    .cursor_pointer()
                    .text_color(if active { foreground } else { muted })
                    .when(active, |chip| chip.bg(selection))
                    .when(!active, |chip| chip.hover(move |chip| chip.bg(hover)))
                    .child(label)
                    .on_click(move |_, window, cx| on_pick(filter, window, cx))
            }))
    }
}
