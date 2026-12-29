use ade_core::wish::Consequence;
use ade_core::{SessionId, time};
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
use super::cut::{Cut, cut};
use super::held::{Folding, Held, Turn};
use super::keys::{Keys, Spot};
use super::line::waits_for;
use super::sections::Item;
use super::turn::{coming, words};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::{Change, Cockpit};
use crate::fill;
use crate::motion::{Edge, now};
use crate::sidebar::Rooms;
use crate::signal::{Told, own, spoken};
use crate::surface::{beneath_what_waits, insets_of_what_waits};
use crate::tokens::{Type, home, island, leaf, press, radius, size, space};
use crate::widgets::{inline_icon, mono, plain};
use crate::words::Words as _;
use crate::{ids, session_menu};

pub(super) struct Ask {
    pub(super) held: Entity<Held>,
    asked: Option<(Entry, Wants)>,
    folding: Option<Folding>,
    stands_still: bool,
}

#[derive(Clone, Copy)]
struct Opened {
    head: f32,
    words: f32,
    width: Pixels,
}

fn held(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> (Entity<Held>, bool) {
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
    (held, is_new)
}

impl Ask {
    pub(super) fn of(
        cockpit: &Entity<Cockpit>,
        waiting: &[Entry],
        (grows, rooms): (Pixels, &Entity<Rooms<Item>>),
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (held, is_new) = held(cockpit, window, cx);
        let chosen = held.read(cx).chosen;
        let at = now(cx);
        let answered = held.read(cx).just_answered(at);
        let stands_still = answered.is_some();
        let asked = answered.or_else(|| {
            let is_chosen = |entry: &&Entry| Some(entry.session.id) == chosen;
            let entry = waiting.iter().find(is_chosen).or(waiting.first())?.clone();
            let wants = Wants::of(&entry, cockpit.read(cx).state());
            let asked = (entry, wants);
            Some(held.read(cx).answered_already(&asked, at).unwrap_or(asked))
        });
        let shown = asked.clone();
        if is_new {
            held.update(cx, |held, _| held.begins_with(shown));
        } else {
            let next = shown.as_ref().map(|(entry, _)| entry.session.id);
            let waits = |id| waiting.iter().any(|entry| entry.session.id == id);
            let is_next = |item: &Item| next.is_some() && item.session() == next;
            let turn = match held.read(cx).is_over(next, waits) {
                true => rooms
                    .update(cx, |rooms, _| rooms.lets_go(is_next, at))
                    .map_or(Turn::Opens, Turn::TakesOver),
                false => Turn::Swaps,
            };
            held.update(cx, |held, _| held.show(shown, turn, grows, at));
        }
        let moves = !cx.reduce_motion();
        let folding = held.update(cx, |held, _| held.folding(at));
        Self {
            held,
            asked,
            folding: folding.filter(|_| moves),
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
    ) -> Vec<AnyElement> {
        let folding = self.folding.as_ref();
        let folding = folding.map(|folding| folding.drawn(cockpit, width, window, cx));
        let asked = self.asked.as_ref();
        let asked = asked.map(|asked| self.opened(cockpit, asked, keys, width, window, cx));
        folding.into_iter().chain(asked).collect()
    }

    fn opened(
        &self,
        cockpit: &Entity<Cockpit>,
        asked: &(Entry, Wants),
        keys: &Keys,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (at, moves) = (now(cx), !cx.reduce_motion());
        let held = self.held.read(cx);
        let (since, room, arrival) = (held.since, held.room(at), held.arrival());
        let edge = Edge::shown(true, since, window, cx);
        let words = match arrival.words_wait {
            true => edge.words,
            false => words(since, window, cx),
        };
        let head = match arrival.head_stands {
            true => 1.0,
            false => words,
        };
        let opened = Opened { head, words, width };
        let whole = self.whole(cockpit, asked, keys, opened, window, cx);
        let card = on_a_card(asked.0.session.id, whole, cx);
        framed(room.filter(|_| moves))
            .child(inside().child(self.measured()).child(card))
            .into_any_element()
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
        opened: Opened,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let id = entry.session.id;
        let cut = cut_command(wants, opened.width, window, cx);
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
            let way = to_the_chat(ids::HOME_ASK_CHAT.into(), cockpit, id)
                .label(say::home::open_the_chat())
                .word(cx.theme().muted_foreground, cx)
                .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
                .ml(-press::PAD);
            h_flex().pt(space::S2).child(way)
        });
        let words = coming(opened.words)
            .child(question(wants))
            .children(wants.follows.iter().map(|what| consequence(*what, cx)))
            .children(command)
            .children(options)
            .children(chat)
            .children(grant)
            .children(answer);
        v_flex()
            .relative()
            .w_full()
            .child(asker.sight(cx))
            .child(head(cockpit, &self.held, entry, keys, cx).opacity(opened.head))
            .child(words)
    }
}

pub(super) fn framed(room: Option<Pixels>) -> Div {
    div()
        .flex_none()
        .w_full()
        .when_some(room, |frame, room| frame.h(room).overflow_hidden())
}

fn on_a_card(session: SessionId, whole: Div, cx: &App) -> Div {
    let beneath = beneath_what_waits(ids::lit_on_home(session), radius::XL, true, cx)
        .left(-island::PAD)
        .right(-island::PAD)
        .top(-island::PAD)
        .bottom(-island::PAD)
        .test_support();
    div().relative().w_full().child(beneath).child(whole)
}

pub(super) fn inside() -> Div {
    div()
        .relative()
        .flex_none()
        .w_full()
        .px(island::PAD)
        .pt(island::PAD)
        .pb(island::PAD + island::GAP)
}

pub(super) fn head_high() -> Pixels {
    size::KEY.px() + home::ISLAND_GAP + size::TITLE_LINE.px()
}

pub(super) fn question(wants: &Wants) -> Div {
    div()
        .w_full()
        .pt(space::S1)
        .type_title()
        .child(plain(wants.title.clone().into()))
}

pub(super) fn cut_command(wants: &Wants, width: Pixels, window: &Window, cx: &App) -> Option<Cut> {
    let width = width - space::S4 * 2.;
    let text = wants.command.as_deref()?;
    Some(cut(text, home::COMMAND_LINES, width, window, cx))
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
    let place = told.place.map(|place| {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .type_meta()
            .text_color(quiet)
            .child(place)
    });
    let who = h_flex().id(ids::session_menu(PLACE, id));
    let who = keys
        .walkable(who, spot, spoken(session, &entry.line), press, cx)
        .cursor_pointer()
        .min_w_0()
        .max_w_full()
        .h(size::TITLE_LINE)
        .type_body()
        .child(div().min_w_0().truncate().font_medium().child(told.title))
        .test_support()
        .map(|who| keys.stop(spot, who, cx))
        .context_menu(session_menu::menu(cockpit, id))
        .occlude(true);
    let over = h_flex()
        .w_full()
        .h(size::KEY)
        .gap(space::S2)
        .child(own(id, PLACE))
        .child(place.unwrap_or_else(|| div().flex_1()))
        .child(waits_for(session, time::now(), cx));
    v_flex()
        .w_full()
        .h(head_high())
        .gap(home::ISLAND_GAP)
        .child(over)
        .child(h_flex().w_full().child(who))
}

pub(super) fn consequence(what: Consequence, cx: &App) -> Div {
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

pub(super) fn command(cut: &Cut, cx: &App) -> Div {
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
        .bg(insets_of_what_waits(cx).rest)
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
