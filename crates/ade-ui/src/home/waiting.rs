use std::rc::Rc;

use ade_core::{SessionId, time};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div, point, px,
};

use super::ask::to_the_chat;
use super::cut::{Cut, cut};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::line::{card_frame, last_place, waits_for};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::signal::{Told, own, spoken};
use crate::tokens::{Type, home, press, size, space};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;
use crate::{ids, session_menu};

#[derive(Clone)]
pub(super) struct Waiting {
    pub(super) entry: Entry,
    said: SharedString,
    command: Option<Rc<Cut>>,
}

impl Waiting {
    pub(super) fn of(
        entry: Entry,
        cockpit: &Entity<Cockpit>,
        width: Pixels,
        window: &Window,
        cx: &App,
    ) -> Self {
        let wants = Wants::of(&entry, cockpit.read(cx).state());
        let width = width - home::WAY - space::S4;
        let command = wants.command.as_deref();
        let command = command.map(|it| cut(it, home::WAITS_LINES, width, window, cx));
        let command = command.filter(|cut| cut.hidden == 0);
        Self {
            entry,
            said: in_one_line(&wants.title),
            command: command.map(Rc::new),
        }
    }

    pub(super) fn height(&self) -> Pixels {
        let command = self.command.as_ref();
        let command = command.map(|cut| size::CODE_LINE * cut.lines as f32);
        let pads = (home::WAITS_PAD + home::CARD_PAD) * 2. + home::CARD_GAP;
        pads + size::TITLE_LINE * 2. + command.unwrap_or_default()
    }

    fn way(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
        let id = self.entry.session.id;
        to_the_chat(ids::home_answer(id), cockpit, id)
            .label(self.entry.way())
            .word(cx.theme().foreground, cx)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
            .mr(-press::PAD)
            .tab_stop(false)
    }

    fn told(&self, cx: &App) -> Div {
        let theme = cx.theme();
        let command = self.command.as_ref();
        let command = command.map(|cut| {
            let command = mono(cut.shown.clone(), cx).w_full();
            command.text_color(theme.muted_foreground)
        });
        let said = div()
            .h(size::TITLE_LINE)
            .truncate()
            .type_body()
            .text_color(theme.foreground)
            .child(self.said.clone());
        v_flex()
            .w_full()
            .child(said.test_text(self.said.clone()))
            .children(command)
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        held: &Entity<Held>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let session = &self.entry.session;
        let id = session.id;
        let spot = Spot::Session(id);
        let now = time::now();
        let told = Told::of(session, &self.entry.line, cockpit.read(cx));
        let acts = keys.acts(spot, window, cx);
        let press = opens(id, held, keys, cx);
        let pressed = press.clone();
        let quiet = cx.theme().muted_foreground;
        let place = told
            .place
            .map(|place| div().flex_none().text_color(quiet).child(place));
        let title = h_flex()
            .w_full()
            .h(size::TITLE_LINE)
            .gap(space::S3)
            .type_body()
            .child(div().min_w_0().truncate().font_medium().child(told.title))
            .children(place);
        let sign = h_flex()
            .flex_none()
            .w(home::SIGNS)
            .h(size::TITLE_LINE)
            .child(own(id, PLACE));
        let age = waits_for(session, now, cx);
        let end = h_flex()
            .flex_none()
            .h(size::TITLE_LINE * 2.)
            .gap(space::S4)
            .child(last_place(cockpit, (id, PLACE), acts, Some(age)))
            .child(self.way(cockpit, cx));
        let row = h_flex().id(ids::session_menu(PLACE, id)).size_full();
        let row = keys
            .walkable(row, spot, spoken(session, &self.entry.line), press, cx)
            .cursor_pointer()
            .items_start()
            .gap(space::S4)
            .py(home::WAITS_PAD + home::CARD_PAD)
            .child(
                h_flex().flex_1().min_w_0().items_start().child(sign).child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(title)
                        .child(self.told(cx)),
                ),
            )
            .child(end)
            .test_support()
            .map(|row| keys.stop(spot, row, cx))
            .context_menu(session_menu::menu(cockpit, id))
            .occlude(true);
        let card = card_frame(id, self.height(), keys, spot, window, cx)
            .cursor_pointer()
            .on_click(move |_, window, cx| pressed(window, cx))
            .child(row.relative())
            .test_support();
        div()
            .h(self.height())
            .pt(home::CARD_GAP)
            .child(card)
            .into_any_element()
    }
}

fn in_one_line(words: &str) -> SharedString {
    let words: Vec<&str> = words.split_whitespace().collect();
    words.join(" ").into()
}

fn opens(
    id: SessionId,
    held: &Entity<Held>,
    keys: &Keys,
    cx: &App,
) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
    let (held, scroll) = (held.clone(), keys.scroll(cx));
    move |_, cx| {
        scroll.set_offset(point(px(0.), px(0.)));
        held.update(cx, |held, cx| {
            held.chosen = Some(id);
            cx.notify();
        });
    }
}
