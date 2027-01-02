mod around;
mod ask;
mod body;
mod cut;
mod eye;
mod feed;
mod fell;
mod film;
mod fold;
mod follow;
mod ground;
mod head;
mod keys;
mod line;
pub(crate) mod measure;
mod opening;
mod page;
mod paint;
mod plan;
mod plate;
mod ring;
mod rows;
pub(crate) mod sample;
mod scale;
mod score;
mod telling;
mod tree;
mod who;
mod whole;
mod wires;
mod words;

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use ade_core::{EventId, SessionId};
use chrono::{DateTime, Utc};
use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Context, Entity, Pixels, ScrollHandle, Subscription, Task, TestSupportExt, Window, div,
};

use crate::cockpit::Cockpit;
use crate::focus::Walk;
use crate::ids;
use crate::session::SessionView;
use crate::session::beside::CardsMoved;
use crate::tokens::space;
use eye::Arrivals;
use film::{Film, Line};
use follow::End;
use opening::{Opening, Told};
pub(crate) use plan::Place;
use plan::Room;
use plate::Plate;
use wires::Places;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Only {
    #[default]
    Everyone,
    One(Option<EventId>),
}

type Track = Rc<Cell<Option<Bounds<Pixels>>>>;

pub struct TeamView {
    cockpit: Entity<Cockpit>,
    session: Entity<SessionView>,
    shown: Option<SessionId>,
    of_team: Option<DateTime<Utc>>,
    seen: Arrivals,
    film: Option<Film>,
    member: Option<Option<EventId>>,
    only: Only,
    walk: Walk<Place>,
    walked: bool,
    lit: Option<EventId>,
    was_a_score: bool,
    is_held: bool,
    track: Track,
    line: Line,
    told: Told,
    result: Option<Opening>,
    plate: Plate,
    kept_open: HashSet<Place>,
    places: Places,
    room: Rc<Cell<Option<Room>>>,
    rows: ScrollHandle,
    feed: ScrollHandle,
    page: ScrollHandle,
    end: Rc<Cell<End>>,
    ticking: Option<Task<()>>,
    stepping: Option<Task<()>>,
    _following: [Subscription; 2],
}

impl TeamView {
    pub fn new(
        cockpit: Entity<Cockpit>,
        session: Entity<SessionView>,
        cx: &mut Context<Self>,
    ) -> Self {
        let following = [
            cx.observe(&cockpit, |this, _, cx| this.follow(cx)),
            cx.subscribe(&session, |_, _, _: &CardsMoved, cx| cx.notify()),
        ];
        Self {
            cockpit,
            session,
            shown: None,
            of_team: None,
            seen: Arrivals::default(),
            film: None,
            member: None,
            only: Only::default(),
            walk: Walk::new(cx),
            walked: false,
            lit: None,
            was_a_score: false,
            is_held: false,
            track: Track::default(),
            line: Line::default(),
            told: Told::default(),
            result: None,
            plate: Plate::default(),
            kept_open: HashSet::new(),
            places: Places::default(),
            room: Rc::default(),
            rows: ScrollHandle::new(),
            feed: ScrollHandle::new(),
            page: ScrollHandle::new(),
            end: Rc::default(),
            ticking: None,
            stepping: None,
            _following: following,
        }
    }

    pub fn open_member(&mut self, key: Option<EventId>, cx: &mut Context<Self>) {
        self.member = Some(key);
        self.put_the_plate_away();
        self.walk.stand(Place::Member(key));
        self.page.set_offset(gpui_kit::Point::default());
        cx.notify();
    }

    fn enter(&mut self, key: Option<EventId>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_member(key, cx);
        window.focus(self.walk.focus(), cx);
    }

    fn press_member(&mut self, key: Option<EventId>, window: &mut Window, cx: &mut Context<Self>) {
        let picture = self.live(cx).filter(|_| self.film.is_none());
        let ask = picture.and_then(|picture| Some(picture.who(key)?.asks().first()?.id));
        let ask = ask.filter(|ask| self.session.read(cx).shows_card(*ask));
        match ask {
            Some(ask) => self.show_card(ask, window, cx),
            None => self.enter(key, window, cx),
        }
    }

    fn turn_the_talk(&mut self, cx: &mut Context<Self>) {
        if !self.kept_open.remove(&Place::Talk) {
            self.kept_open.insert(Place::Talk);
        }
        self.end.set(End::default());
        cx.notify();
    }

    fn open_fold(&mut self, fold: Place, cx: &mut Context<Self>) {
        self.kept_open.insert(fold);
        cx.notify();
    }

    pub fn close_member(&mut self, cx: &mut Context<Self>) {
        self.member = None;
        cx.notify();
    }

    pub fn take_the_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.walked = false;
        window.focus(self.walk.focus(), cx);
        cx.notify();
    }

    pub fn is_walked(&self) -> bool {
        self.walked
    }

    pub fn lit(&self) -> Option<EventId> {
        self.lit
    }

    pub fn opened(&self) -> Option<Option<EventId>> {
        self.member
    }

    pub fn show_only_of(&mut self, key: Option<EventId>, cx: &mut Context<Self>) {
        self.show_only(Only::One(key), cx);
    }

    pub fn is_filtered(&self) -> bool {
        self.only != Only::Everyone
    }

    fn show_only(&mut self, only: Only, cx: &mut Context<Self>) {
        self.only = only;
        cx.notify();
    }

    fn show_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.open_drawn_file(session, path, cx);
        });
    }

    fn show_changes(&mut self, key: Option<EventId>, cx: &mut Context<Self>) {
        let picture = self.live(cx);
        let first = picture.and_then(|picture| {
            let file = picture.files_of(key).next()?;
            Some(file.path.clone())
        });
        if let Some(path) = first {
            self.show_file(&path, cx);
        }
    }

    fn show_in_chat(&mut self, key: EventId, cx: &mut Context<Self>) {
        let elsewhere = self.cockpit.read(cx).selected() != self.shown;
        let Some(shown) = self.shown.filter(|_| elsewhere) else {
            self.session.update(cx, |session, cx| {
                session.go_to(key, cx);
            });
            return;
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_session(shown, cx));
        let chat = self.session.clone();
        cx.defer(move |cx| {
            chat.update(cx, |session, cx| session.go_to(key, cx));
        });
    }

    fn show_card(&mut self, card: EventId, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit.update(cx, |cockpit, cx| cockpit.show_chat(cx));
        self.session
            .update(cx, |session, cx| session.reach_card(card, window, cx));
    }
}

impl Render for TeamView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self.body(window, cx);
        let holds_the_keys = self.member.is_some();
        let keys = div()
            .id(ids::TEAM_KEYS)
            .size_full()
            .px(space::S3)
            .pb(space::S3)
            .on_any_mouse_down(cx.listener(|this, _, _, _| this.walked = false))
            .on_key_down(cx.listener(|this, event, window, cx| {
                if this.key(event, window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .children(body);
        let keys = match holds_the_keys {
            true => keys.track_focus(self.walk.focus()),
            false => keys,
        };
        div().id(ids::TEAM).size_full().child(keys).test_support()
    }
}
