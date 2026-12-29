use std::rc::Rc;

use ade_core::{SessionId, time};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div, point, px,
};

use super::ask::to_the_chat;
use super::cut::{Cut, cut};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::line::{Sheet, island_frame, last_place, waits_for};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::names::Script;
use crate::signal::{Told, own, spoken};
use crate::tokens::{Type, face, home, island, radius, size, space, width};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;
use crate::{ids, session_menu};

#[derive(Clone)]
pub(super) struct Waiting {
    pub(super) entry: Entry,
    said: SharedString,
    lines: usize,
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
        let command = wants.command.as_deref();
        let command = command.map(|it| cut(it, home::WAITS_LINES, width, window, cx));
        let command = command.filter(|cut| cut.hidden == 0);
        let said = in_one_line(&wants.title);
        let reach = Script::words(face::BODY.px()).reaches(&said, window, cx);
        let lines = (reach * home::WRAPS / width).ceil() as usize;
        Self {
            entry,
            said,
            lines: lines.clamp(1, home::WAITS_SAID),
            command: command.map(Rc::new),
        }
    }

    pub(super) fn height(&self) -> Pixels {
        let command = self.command.as_ref();
        let command = command.map(|cut| size::CODE_LINE * cut.lines as f32);
        let said = size::TITLE_LINE * (1 + self.lines) as f32;
        let lines = size::KEY.px() + said + home::FOOT.px();
        island::PAD * 2. + home::ISLAND_GAP * 2. + lines + command.unwrap_or_default()
    }

    fn way(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
        let id = self.entry.session.id;
        to_the_chat(ids::home_answer(id), cockpit, id)
            .label(self.entry.way())
            .small()
            .offered(cx.theme().foreground, cx)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
            .flex_none()
            .tab_stop(false)
    }

    fn told(&self, cx: &App) -> Div {
        let theme = cx.theme();
        let command = self.command.as_ref();
        let command = command.map(|cut| {
            let command = mono(cut.shown.clone(), cx).w_full();
            command.text_color(theme.muted_foreground)
        });
        let whole = self.said.clone();
        let said = div()
            .id(ids::session_words(PLACE, self.entry.session.id))
            .h(size::TITLE_LINE * self.lines as f32)
            .line_clamp(self.lines)
            .type_body()
            .text_color(theme.foreground)
            .child(self.said.clone())
            .tooltip(move |window, cx| {
                let whole = whole.clone();
                let told = move |_: &mut Window, _: &mut App| {
                    div()
                        .id(ids::HOME_WAITS_TOLD)
                        .max_w(width::POPOVER)
                        .py(space::S1)
                        .type_meta()
                        .child(whole.clone())
                        .test_text(whole.clone())
                };
                Tooltip::element(told).build(window, cx)
            });
        v_flex()
            .w_full()
            .child(said.test_text(self.said.clone()).test_support())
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
        let place = told.place.map(|place| {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(quiet)
                .child(place)
        });
        let title = div()
            .w_full()
            .h(size::TITLE_LINE)
            .truncate()
            .type_body()
            .font_medium()
            .child(told.title);
        let head = h_flex()
            .w_full()
            .h(size::KEY)
            .gap(space::S2)
            .child(own(id, PLACE))
            .child(place.unwrap_or_else(|| div().flex_1()))
            .child(waits_for(session, now, cx));
        let foot = h_flex()
            .w_full()
            .h(home::FOOT)
            .child(self.way(cockpit, cx))
            .child(div().flex_1())
            .child(last_place(cockpit, (id, PLACE), acts, None));
        let said = v_flex().w_full().child(title).child(self.told(cx));
        let row = v_flex().id(ids::session_menu(PLACE, id)).size_full();
        let row = keys
            .walkable(row, spot, spoken(session, &self.entry.line), press, cx)
            .rounded(radius::XL)
            .cursor_pointer()
            .p(island::PAD)
            .gap(home::ISLAND_GAP)
            .child(head)
            .child(said)
            .child(foot)
            .test_support()
            .map(|row| keys.stop(spot, row, cx))
            .context_menu(session_menu::menu(cockpit, id))
            .occlude(true);
        island_frame(ids::home_card(id), Sheet::Waits(id), keys, spot, window, cx)
            .h(self.height())
            .cursor_pointer()
            .on_click(move |_, window, cx| pressed(window, cx))
            .child(row)
            .test_support()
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
