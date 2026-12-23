mod ask;
mod eye;
mod feed;
mod film;
mod follow;
mod head;
mod keys;
mod lanes;
mod page;
mod paint;
pub(crate) mod sample;
mod scale;
mod score;
mod thread;
mod tree;
mod who;
mod words;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{EventId, SessionId};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, ScrollHandle, Subscription, Task, TestSupportExt, Window, div,
};

use crate::cockpit::Cockpit;
use crate::focus::Walk;
use crate::ids;
use crate::motion::now;
use crate::session::cards::Rest;
use crate::session::{CardsMoved, SessionView};
use crate::tokens::space;
use eye::{Arrivals, Eye, Seen};
use film::Film;
use follow::{End, Kept};
use who::Cast;

const LOOK: &str = "USTA_TEAM_LOOK";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Tree,
    Score,
    Thread,
}

impl Look {
    fn wanted() -> Self {
        match std::env::var(LOOK).as_deref() {
            Ok("score") => Look::Score,
            Ok("thread") => Look::Thread,
            _ => Look::Tree,
        }
    }
}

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
    look: Look,
    seen: Arrivals,
    film: Option<Film>,
    member: Option<Option<EventId>>,
    only: Only,
    rests: HashMap<EventId, Rc<Rest>>,
    walk: Walk<Option<EventId>>,
    rows: ScrollHandle,
    feed: ScrollHandle,
    page: ScrollHandle,
    end: Rc<Cell<End>>,
    kept: RefCell<Option<Kept>>,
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
            look: Look::wanted(),
            seen: Arrivals::default(),
            film: None,
            member: None,
            only: Only::default(),
            rests: HashMap::new(),
            walk: Walk::new(cx),
            rows: ScrollHandle::new(),
            feed: ScrollHandle::new(),
            page: ScrollHandle::new(),
            end: Rc::default(),
            kept: RefCell::default(),
            ticking: None,
            stepping: None,
            _following: following,
        }
    }

    pub fn look_like(&mut self, look: Look, cx: &mut Context<Self>) {
        self.look = look;
        cx.notify();
    }

    pub fn open_member(&mut self, key: Option<EventId>, cx: &mut Context<Self>) {
        self.member = Some(key);
        self.walk.stand(key);
        self.page.set_offset(gpui_kit::Point::default());
        cx.notify();
    }

    pub fn close_member(&mut self, cx: &mut Context<Self>) {
        self.member = None;
        cx.notify();
    }

    pub fn take_the_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(self.walk.focus(), cx);
        cx.notify();
    }

    pub fn opened(&self) -> Option<Option<EventId>> {
        self.member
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
        let cast = Cast::of(&picture);
        let cards = match self.film {
            Some(_) => Vec::new(),
            None => self.asks((&picture, &cast), window, cx),
        };
        self.lay_the_walk(&picture, window, cx);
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
        let body = page.unwrap_or_else(|| {
            let drawn = match view.look {
                Look::Tree => view.tree(whole.0, whole.1, &eye, window, cx),
                Look::Score => view.score(whole.0, whole.1, &eye, window, cx),
                Look::Thread => view.thread(whole.0, whole.1, &eye, window, cx),
            };
            v_flex()
                .size_full()
                .child(view.head(whole.0, &eye, cx))
                .children(view.found(whole.0, cx))
                .child(div().flex_1().min_h_0().w_full().child(drawn))
                .into_any_element()
        });
        let is_moving = eye.moves() || view.film.as_ref().is_some_and(Film::plays);
        if is_moving && !is_still {
            window.request_animation_frame();
        }
        let ticks = view.film.is_none() && !picture.is_over() && !is_still;
        let bar = view.film_bar(cx);
        if ticks {
            self.keep_the_clock(cx);
        }
        Some(
            v_flex()
                .size_full()
                .child(div().flex_1().min_h_0().w_full().child(body))
                .children(cards)
                .children(bar)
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
