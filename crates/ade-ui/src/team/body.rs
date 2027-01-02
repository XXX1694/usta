use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use ade_core::{EventId, Picture};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Window, div};

use super::TeamView;
use super::around::Around;
use super::eye::{Eye, Seen};
use super::film::Film;
use super::head::who_concludes;
use super::opening::Opening;
use super::plan::Plan;
use super::scale::{Lanes, Scale};
use super::score;
use super::who::Cast;
use super::words::urgent;
use crate::glance::glance;
use crate::ids;
use crate::motion::{entering_in, now};
use crate::tokens::motion::WORDS_COME;
use crate::tokens::{leaf, sheet, space};

fn lanes(width: f32) -> Lanes {
    let edge = f32::from(space::S2);
    Lanes {
        left: edge,
        right: width - edge,
    }
}

impl TeamView {
    fn picture_now(
        &mut self,
        live: &Rc<Picture>,
        at: Instant,
        cx: &mut Context<Self>,
    ) -> Option<(Rc<Picture>, Rc<Picture>)> {
        self.end_the_film_at_its_end(at, cx);
        match &self.film {
            Some(film) => Some((film.picture(at)?, Rc::clone(&film.whole))),
            None => {
                self.seen.meet(live, at);
                Some((Rc::clone(live), Rc::clone(live)))
            }
        }
    }

    fn turns_whole(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let is_a_score = self.is_a_score(cx);
        if std::mem::replace(&mut self.was_a_score, is_a_score) != is_a_score {
            self.put_the_plate_away();
            self.places.borrow_mut().clear();
            if is_a_score {
                window.focus(self.walk.focus(), cx);
            }
        }
        is_a_score
    }

    pub(super) fn body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let at = now(cx);
        let is_still = cx.reduce_motion();
        let is_a_score = self.turns_whole(window, cx);
        let live = self.live(cx)?;
        let (picture, whole) = self.picture_now(&live, at, cx)?;
        let session = self.cockpit.read(cx).session_of_the_panel()?;
        let cast = Cast::of(&whole, &session.project_root);
        let is_a_film = self.film.is_some();
        let beside = match is_a_film {
            true => None,
            false => self.shown_beside(&picture, cx),
        };
        let cards = self.asks((&picture, &cast), beside, window, cx);
        let tools = self.tools_asked_for(&picture, cx);
        self.open_what_is_told((&live, &cast), &tools, beside, at);
        let room = self.room_now().unwrap_or(Self::roomy_guess(window));
        let inner = room.width - f32::from(score::side(room)) * 2.0;
        let plan = match is_a_score {
            true => Plan::of_a_score(
                &whole,
                (
                    inner,
                    score::room_for_voices(room, whole.shared_files().count()),
                ),
                &self.kept_open,
            ),
            false => Plan::of(&picture, room, &self.kept_open),
        };
        self.lay_the_walk(plan.order(), window, cx);
        let (story, scale) = match &self.film {
            Some(film) => (film.story(at), film.scale()),
            None => {
                let now = ade_core::time::now();
                (now, Scale::of(&picture, now))
            }
        };
        let line = match &self.film {
            Some(film) => film.share(at),
            None if is_still => 1.0,
            None => self.line.towards(1.0, at),
        };
        let seen = match &self.film {
            Some(film) => Seen::Film {
                reel: &film.reel,
                at: film.at(at),
                from: film.from(),
                plays: film.plays(),
            },
            None => Seen::Live(&self.seen),
        };
        let eye = Eye::new(story, seen, at, is_still);
        let (pointed, hand) = glance(&ids::TEAM_GLANCE.into(), window, cx);
        let hand = hand.measured_by(&self.track);
        let view = &*self;
        let around = Around {
            picture: &picture,
            whole: &whole,
            cast: &cast,
            tools: &tools,
            beside,
            plan: &plan,
            scale,
            lanes: match is_a_score {
                true => score::lanes(inner),
                false => lanes(room.width),
            },
            eye: &eye,
            line,
            pointed: (pointed, hand),
            is_a_score,
        };
        let page = view.member.and_then(|key| {
            let team = view.cockpit.read(cx).team_of_the_panel()?;
            view.page((team, key), (&picture, &cast), &eye, cx)
        });
        let page = page.map(|page| match is_a_score {
            true => div()
                .size_full()
                .max_w(leaf::PAGE)
                .child(page)
                .into_any_element(),
            false => page,
        });
        let body = page.unwrap_or_else(|| view.list(&around, &live, window, cx));
        let files = whole.shared_files().count();
        let left = score::left_below(room, files, plan.rows.len());
        let is_moving =
            eye.moves() || view.line.moves(at) || view.film.as_ref().is_some_and(Film::plays);
        if is_moving && !is_still {
            window.request_animation_frame();
        }
        if !is_a_film && !picture.is_over() && !is_still {
            self.keep_the_clock(cx);
        }
        let whole = v_flex()
            .size_full()
            .child(div().flex_1().min_h_0().w_full().child(body))
            .children(cards.map(|cards| {
                match is_a_score {
                    true => div()
                        .relative()
                        .top(-left)
                        .px(score::side(room))
                        .child(div().max_w(sheet::MEASURE).child(cards))
                        .into_any_element(),
                    false => cards,
                }
            }));
        Some(whole.into_any_element())
    }

    fn open_what_is_told(
        &mut self,
        (live, cast): (&Picture, &Cast),
        tools: &HashMap<EventId, String>,
        beside: Option<EventId>,
        at: Instant,
    ) {
        let is_told = self.film.is_none() && who_concludes(live).is_some();
        let result = self.result.get_or_insert(Opening::standing(is_told));
        result.turn(is_told, at);
        if self.film.is_some() {
            self.told.meet(Vec::new(), at);
            return;
        }
        let everyone = std::iter::once(&live.main).chain(&live.members);
        let lines = everyone.filter_map(|member| {
            let ask = member.asks().first().map(|ask| ask.id);
            let is_beside = ask.is_some() && ask == beside;
            let tool = ask.and_then(|ask| tools.get(&ask)).map(String::as_str);
            let told = urgent(member, live, tool).filter(|_| !is_beside)?;
            Some((member.key(), told.near(cast)))
        });
        self.told.meet(lines.collect(), at);
    }

    fn list(
        &self,
        around: &Around<'_>,
        live: &Picture,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let measured = |body: AnyElement| {
            let place = div().relative().flex_1().min_h_0().w_full();
            place.child(self.watch_the_room()).child(body)
        };
        let list = v_flex().size_full();
        if around.is_a_score {
            let score = self.score(around, live, window, cx);
            let score = div().size_full().child(score);
            let score = entering_in(WORDS_COME, score, ids::TEAM_SCORE.into(), cx);
            return list.child(measured(score)).into_any_element();
        }
        list.child(self.head(around, window, cx))
            .children(self.found((live, around.cast), window, cx))
            .child(measured(self.tree(around, window, cx)))
            .into_any_element()
    }
}
