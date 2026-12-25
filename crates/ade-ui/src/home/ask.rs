use ade_core::SessionId;
use ade_core::wish::Consequence;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Pixels, TestSupportExt, Window, canvas, div,
};

use super::answering::Asker;
use super::cut::{Cut, Face, cut};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::turn::{coming, words};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::{Change, Cockpit};
use crate::fill;
use crate::motion::now;
use crate::signal::{Told, mark, spoken};
use crate::tokens::{Type, home, leaf, press, radius, size, space};
use crate::widgets::{inline_icon, mono, plain};
use crate::words::Words as _;
use crate::{ids, session_menu};

pub(super) struct Ask {
    pub(super) held: Entity<Held>,
    asked: Option<(Entry, Wants)>,
    stands_still: bool,
}

impl Ask {
    pub(super) fn of(
        cockpit: &Entity<Cockpit>,
        waiting: &[Entry],
        grows: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let mut is_new = false;
        let held = window.use_keyed_state(ids::HOME_ASK, cx, |_, cx| {
            is_new = true;
            cx.subscribe(cockpit, |held: &mut Held, _, change: &Change, cx| {
                if let Change::AnswerLost(card) = change {
                    held.asks_again(*card);
                    cx.notify();
                }
            })
            .detach();
            Held::default()
        });
        let chosen = held.read(cx).chosen;
        let at = now(cx);
        let answered = held.read(cx).just_answered(at);
        let stands_still = answered.is_some();
        if stands_still {
            window.request_animation_frame();
        }
        let asked = answered.or_else(|| {
            let is_chosen = |entry: &&Entry| Some(entry.session.id) == chosen;
            let entry = waiting.iter().find(is_chosen).or(waiting.first())?.clone();
            let wants = Wants::of(&entry, cockpit.read(cx).state());
            Some((entry, wants))
        });
        let shown = asked.clone();
        held.update(cx, |held, _| match is_new {
            true => held.begins_with(shown),
            false => held.show(shown, grows, at),
        });
        Self {
            held,
            asked,
            stands_still,
        }
    }

    pub(super) fn session(&self) -> Option<SessionId> {
        self.asked.as_ref().map(|(entry, _)| entry.session.id)
    }

    pub(super) fn stands_still(&self) -> bool {
        self.stands_still
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (at, moves) = (now(cx), !cx.reduce_motion());
        let held = self.held.read(cx);
        let (since, room) = (held.since, held.room(at).filter(|_| moves));
        if room.is_some() {
            window.request_animation_frame();
        }
        let body = self.asked.as_ref().map(|asked| {
            let whole = self.whole(cockpit, asked, keys, width, window, cx);
            coming(words(since, window, cx)).child(whole)
        });
        if body.is_none() && room.is_none() {
            return None;
        }
        let lane = home::SIGNS + space::S2;
        let inside = div()
            .relative()
            .flex_none()
            .w_full()
            .px(lane)
            .pt(home::OVER_THE_QUESTION)
            .child(self.measured())
            .children(body);
        let frame = div()
            .flex_none()
            .mx(-lane)
            .when_some(room, |frame, room| frame.h(room).overflow_hidden())
            .child(inside);
        Some(frame.into_any_element())
    }

    fn measured(&self) -> impl IntoElement + use<> {
        let held = self.held.clone();
        canvas(
            move |bounds, window, cx| {
                let height = bounds.size.height;
                let moves = held.update(cx, |held, _| held.measured(height));
                if moves {
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    fn whole(
        &self,
        cockpit: &Entity<Cockpit>,
        (entry, wants): &(Entry, Wants),
        keys: &Keys,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let id = entry.session.id;
        let question = div()
            .w_full()
            .pt(space::S1)
            .type_opening()
            .child(plain(wants.title.clone().into()));
        let cut = wants.command.as_deref().map(|text| {
            let width = width - space::S4 * 2.;
            cut(text, Face::Code, home::COMMAND_LINES, width, window, cx)
        });
        let is_whole = cut.as_ref().is_some_and(|cut| cut.hidden == 0);
        let command = cut.map(|cut| command(&cut, cx));
        let asker = Asker {
            held: &self.held,
            cockpit,
            session: id,
            keys,
        };
        let options = wants.choice.as_ref();
        let options = options.map(|choice| asker.options(choice, &wants.title, window, cx));
        let grant = wants.grant.as_ref().filter(|_| is_whole);
        let grant = grant.map(|grant| asker.granted(grant, window, cx));
        let answer = (options.is_none() && grant.is_none()).then(|| {
            let way = match (wants.is_shown, &wants.command) {
                (true, _) => to_the_terminal(ids::home_answer(id), cockpit, id)
                    .label(say::cards::answer_in_terminal()),
                (false, Some(_)) => to_the_chat(ids::home_answer(id), cockpit, id)
                    .label(say::team::read_in_the_chat()),
                (false, None) => to_the_chat(ids::home_answer(id), cockpit, id).label(entry.way()),
            };
            let way = way.offered(cx.theme().foreground, cx).min_w(leaf::ACTION);
            h_flex().pt(space::S3).child(way)
        });
        let chat = options.is_some().then(|| {
            to_the_chat(ids::HOME_ASK_CHAT.into(), cockpit, id)
                .label(say::home::open_the_chat())
                .word(cx.theme().muted_foreground, cx)
                .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
                .mr(-press::PAD)
        });
        v_flex()
            .relative()
            .w_full()
            .child(asker.sight(cx))
            .child(head(cockpit, &self.held, entry, keys, cx).children(chat))
            .child(question)
            .children(wants.follows.iter().map(|what| consequence(*what, cx)))
            .children(command)
            .children(options)
            .children(grant)
            .children(answer)
    }
}

fn head(
    cockpit: &Entity<Cockpit>,
    held: &Entity<Held>,
    entry: &Entry,
    keys: &Keys,
    cx: &App,
) -> Div {
    let session = &entry.session;
    let id = session.id;
    let told = Told::of(session, &entry.line, cockpit.read(cx));
    let spot = Spot::Session(id);
    let (entered, held) = (cockpit.clone(), held.clone());
    let press = move |_: &mut Window, cx: &mut App| {
        if held.read(cx).is_spent(now(cx)) {
            return;
        }
        entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    };
    let quiet = cx.theme().muted_foreground;
    let place = told
        .place
        .map(|place| div().flex_none().text_color(quiet).child(place));
    let who = h_flex().id(ids::session_menu(PLACE, id));
    let who = keys
        .walkable(who, spot, spoken(session, &entry.line), press, cx)
        .cursor_pointer()
        .min_w_0()
        .max_w_full()
        .gap(space::S3)
        .type_body()
        .child(div().min_w_0().truncate().font_medium().child(told.title))
        .children(place)
        .test_support()
        .map(|who| keys.stop(spot, who, cx))
        .context_menu(session_menu::menu(cockpit, id))
        .occlude(true);
    let sign = h_flex().absolute().left(-home::SIGNS).h_full().child(mark(
        session,
        entry.line.sign,
        false,
        PLACE,
    ));
    h_flex()
        .relative()
        .w_full()
        .justify_between()
        .gap(space::S3)
        .h(size::HEADLINE)
        .child(sign)
        .child(who)
}

fn consequence(what: Consequence, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .w_full()
        .pt(space::S1)
        .type_body()
        .text_color(match what.is_quiet() {
            true => theme.muted_foreground,
            false => theme.foreground,
        })
        .child(what.said())
}

fn command(cut: &Cut, cx: &App) -> Div {
    let more = (cut.hidden > 0).then(|| {
        div()
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(say::home::more_lines(cut.hidden))
    });
    v_flex()
        .w_full()
        .mt(space::S4)
        .px(space::S4)
        .py(space::S3)
        .gap(space::S1)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .child(mono(cut.shown.clone(), cx).w_full())
        .children(more)
}

fn to_the_terminal(id: ElementId, cockpit: &Entity<Cockpit>, session: SessionId) -> Button {
    let opened = cockpit.clone();
    Button::new(id).on_click(move |_, window, cx| {
        cx.stop_propagation();
        opened.update(cx, |cockpit, cx| {
            cockpit.open_what_waits(session, cx);
            cockpit.open_agent_terminal(window, cx);
        });
    })
}

pub(super) fn to_the_chat(id: ElementId, cockpit: &Entity<Cockpit>, session: SessionId) -> Button {
    let opened = cockpit.clone();
    Button::new(id).on_click(move |_, _, cx| {
        cx.stop_propagation();
        opened.update(cx, |cockpit, cx| cockpit.open_what_waits(session, cx));
    })
}
