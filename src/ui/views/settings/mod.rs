//! Preferences, as a sheet with a section list on the left.

mod accounts;
mod sections;
mod widgets;

use std::rc::Rc;

use gpui::{
    AppContext, Context, Entity, EventEmitter, FontWeight, SharedString, Window, div,
    prelude::*, px, svg,
};

use crate::{
    state::{MailState, Preferences},
    storage::cache,
    ui::{
        components::{icon_button::IconButton, menu::menu_surface},
        icons::Icon,
        theme::{ROW_RADIUS, Theme},
    },
};
use accounts::{AccountForm, ClientIds};

pub enum SettingsEvent {
    Close,
    AddAccount,
    RemoveAccount(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    General,
    Accounts,
    Writing,
    Reading,
    Notifications,
    Shortcuts,
    Storage,
    About,
}

pub struct SettingsView {
    state: Entity<MailState>,
    section: Section,
    /// The account being edited.
    form: Option<AccountForm>,
    /// Bytes of cached mail, measured when the section is opened.
    cache_size: Option<u64>,
    client_ids: Option<ClientIds>,
}

impl EventEmitter<SettingsEvent> for SettingsView {}

impl SettingsView {
    pub fn new(state: Entity<MailState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&state, |_, _, cx| cx.notify()).detach();
        cx.observe_global::<Preferences>(|_, cx| cx.notify()).detach();
        Self {
            state,
            section: Section::General,
            form: None,
            cache_size: None,
            client_ids: None,
        }
    }

    fn open(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.form = None;
        self.client_ids = (section == Section::Accounts).then(|| ClientIds::new(cx));
        match section {
            Section::Storage => self.measure(cx),
            Section::Accounts | Section::Writing => {
                let first = self.state.read(cx).accounts().first().map(|a| a.id);
                if let Some(id) = first {
                    self.edit(id, cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn edit(&mut self, id: u32, cx: &mut Context<Self>) {
        let account = self.state.read(cx).account(id).cloned();
        self.form = account.map(|account| AccountForm::new(account, cx));
        cx.notify();
    }

    fn measure(&mut self, cx: &mut Context<Self>) {
        self.cache_size = None;
        let size = cx.background_spawn(async { cache::total_size() });
        cx.spawn(async move |this, cx| {
            let size = size.await;
            let _ = this.update(cx, |this, cx| {
                this.cache_size = Some(size);
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = crate::i18n::t();
        let theme = cx.global::<Theme>();
        let (muted, border, hover, selection) = (
            theme.muted_foreground,
            theme.border,
            theme.hover,
            theme.selection,
        );
        let sections = [
            (Section::General, Icon::Settings, strings.section_general),
            (Section::Accounts, Icon::User, strings.section_accounts),
            (Section::Writing, Icon::SquarePen, strings.section_writing),
            (Section::Reading, Icon::BookOpen, strings.section_reading),
            (Section::Notifications, Icon::Bell, strings.notifications),
            (Section::Shortcuts, Icon::Keyboard, strings.section_shortcuts),
            (Section::Storage, Icon::Database, strings.section_storage),
            (Section::About, Icon::Info, strings.section_about),
        ];
        let title: SharedString = sections
            .iter()
            .find(|(section, ..)| *section == self.section)
            .map_or("", |(.., label)| label)
            .into();
        let navigation = sections.map(|(section, icon, label)| {
            let active = section == self.section;
            div()
                .id(label)
                .flex()
                .items_center()
                .gap_2()
                .px_2()
                .py_1()
                .rounded(px(ROW_RADIUS))
                .text_size(px(13.))
                .cursor_pointer()
                .when(active, |item| item.bg(selection))
                .when(!active, |item| item.hover(move |item| item.bg(hover)))
                .child(svg().path(icon.asset_path()).size(px(14.)).text_color(muted))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.open(section, cx)))
        });
        let content = match self.section {
            Section::General => self.general(cx),
            Section::Accounts => self.accounts(cx),
            Section::Writing => self.writing(cx),
            Section::Reading => self.reading(cx),
            Section::Notifications => self.notifications(cx),
            Section::Shortcuts => self.shortcuts(cx),
            Section::Storage => self.storage(cx),
            Section::About => self.about(cx),
        };
        let view = cx.entity();
        let close = Rc::new(move |_: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |_, cx| cx.emit(SettingsEvent::Close))
        });

        let sheet = menu_surface(cx)
            .w(px(720.))
            .max_w_full()
            .h(px(520.))
            .max_h_full()
            .flex()
            .flex_row()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap_0p5()
                    .w(px(170.))
                    .p_2()
                    .border_r_1()
                    .border_color(border)
                    .children(navigation),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_between()
                            .px_4()
                            .pt_2()
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(IconButton::new(Icon::X).on_click(close)),
                    )
                    .child(
                        div()
                            .id("settings-content")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .px_4()
                            .py_2()
                            .overflow_y_scroll()
                            .children(content),
                    ),
            );

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .child(div().absolute().size_full().occlude())
            .child(sheet.occlude())
    }
}
