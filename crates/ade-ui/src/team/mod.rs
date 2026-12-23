mod act;
mod around;
mod ask;
mod bars;
mod eye;
mod feed;
mod film;
mod follow;
mod head;
mod keys;
mod page;
mod paint;
mod plan;
mod rows;
pub(crate) mod sample;
mod scale;
mod tree;
mod who;
mod wires;
mod words;

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use ade_core::{EventId, SessionId};
use chrono::{DateTime, Utc};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, ScrollHandle, Subscription, Task, TestSupportExt, Window, div,
};

use crate::cockpit::Cockpit;
use crate::focus::Walk;
use crate::ids;
use crate::motion::now;
use crate::session::SessionView;
use crate::session::beside::CardsMoved;
use crate::tokens::space;
use around::Around;
use eye::{Arrivals, Eye, Seen};
use film::Film;
use follow::End;
pub(crate) use plan::Place;
use plan::{Plan, Room};
use scale::Scale;
use who::Cast;
use wires::Places;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Only {
    #[default]
    Everyone,
    One(Option<EventId>),
}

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
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_drawn_file(path, cx));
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
        self.session.update(cx, |session, cx| {
            session.go_to(key, cx);
        });
    }

    fn show_card(&mut self, card: EventId, window: &mut Window, cx: &mut Context<Self>) {
        self.session
            .update(cx, |session, cx| session.reach_card(card, window, cx));
    }

    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = now(cx);
        let is_still = cx.reduce_motion();
        let live = self.live(cx)?;
        self.end_the_film_at_its_end(at);
        let picture = match &self.film {
            Some(film) => {
                let picture = film.reel.picture(film.at(at))?;
                Rc::new(match film.is_over(at) && live.main.ended().is_some() {
                    true => picture.at_rest(),
                    false => picture,
                })
            }
            None => live,
        };
        if self.film.is_none() {
            self.seen.meet(&picture, at);
        }
        let session = self.cockpit.read(cx).selected_session()?;
        let cast = Cast::of(&picture, &session.project_root);
        let beside = match self.film {
            Some(_) => HashSet::new(),
            None => self.shown_beside(&picture, cx),
        };
        let cards = self.asks((&picture, &cast), &beside, window, cx);
        let room = self.room_now().unwrap_or(Self::roomy_guess(window));
        let plan = Plan::of(&picture, room, &self.kept_open);
        self.lay_the_walk(plan.order(), window, cx);
        let seen = match &self.film {
            Some(film) => Seen::Film {
                reel: &film.reel,
                at: film.at(at),
                from: film.from(),
                plays: film.plays(),
            },
            None => Seen::Live(&self.seen),
        };
        let story = match self.film {
            Some(_) => picture.at,
            None => ade_core::time::now(),
        };
        let eye = Eye::new(story, seen, at, is_still);
        let view = &*self;
        let whole = (&*picture, &cast);
        let page = view.member.and_then(|key| {
            let team = view.cockpit.read(cx).team()?;
            view.page((team, key), whole, &eye, cx)
        });
        let marked = picture.marked();
        let around = Around {
            picture: &picture,
            cast: &cast,
            marked: &marked,
            beside: &beside,
            found: head::who_concludes(&picture),
            plan: &plan,
            scale: Scale::of(&picture, &eye),
            eye: &eye,
        };
        let body = page.unwrap_or_else(|| {
            v_flex()
                .size_full()
                .child(view.head(whole.0, &eye, cx))
                .children(view.found(whole, cx))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .child(view.watch_the_room())
                        .child(view.tree(&around, window, cx)),
                )
                .into_any_element()
        });
        let is_moving = eye.moves() || view.film.as_ref().is_some_and(Film::plays);
        if is_moving && !is_still {
            window.request_animation_frame();
        }
        let ticks = view.film.is_none() && !picture.is_over() && !is_still;
        if ticks {
            self.keep_the_clock(cx);
        }
        Some(
            v_flex()
                .size_full()
                .child(div().flex_1().min_h_0().w_full().child(body))
                .children(cards)
                .into_any_element(),
        )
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
