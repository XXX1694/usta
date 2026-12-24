use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use ade_core::{EventId, Picture};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, FontWeight, Window, div};

use super::TeamView;
use super::around::Around;
use super::bars::stretches;
use super::eye::{Eye, Seen};
use super::film::Film;
use super::head::who_concludes;
use super::look::{Icon, Look};
use super::measure::width_of;
use super::opening::Opening;
use super::plan::{Key, Plan, Row};
use super::scale::{Lanes, Scale};
use super::spots::{Named, Sides, Spot};
use super::view::Turn;
use super::who::Cast;
use super::words::urgent;
use crate::motion::now;
use crate::tokens::{face, space, team};

struct Laid<'a> {
    whole: &'a Picture,
    cast: &'a Cast,
    plan: &'a Plan<'a>,
    scale: Scale,
    lanes: Lanes,
    look: Look,
    turn: Turn,
}

fn lanes(look: Look, width: f32) -> Lanes {
    let edge = f32::from(space::S2);
    let ahead = match look.icon() {
        Icon::AheadOfTheBars => f32::from(team::SLOT + space::S3),
        Icon::InTheBar | Icon::OnlyInTheTree => 0.0,
    };
    Lanes {
        left: edge + ahead,
        right: width - edge,
    }
}

fn spots(sides: &mut Sides, laid: &Laid<'_>, window: &Window, cx: &App) -> HashMap<Key, Spot> {
    let mut spots = HashMap::new();
    for row in &laid.plan.rows {
        let Row::Member { member, depth } = row else {
            continue;
        };
        let name = laid.cast.name(member.key());
        let wide = width_of(&name, face::BODY, FontWeight::MEDIUM, window, cx);
        let room = laid.plan.width - laid.look.text_left(*depth) - f32::from(space::S2);
        let named = Named {
            key: member.key(),
            wide: wide.min(room * team::NAME_SHARE),
            has_an_icon: !member.is_main(),
        };
        let bars = stretches(member, laid.scale, laid.whole.at).into_iter();
        let bars = bars.map(|(from, to)| (laid.lanes.at(from), laid.lanes.at(to)));
        let bars: Vec<(f32, f32)> = bars.collect();
        let is_seen = laid.turn.share > 0.0;
        let (spot, moves) = sides.spot(&named, &bars, (laid.lanes, laid.look), is_seen, cx);
        if moves {
            window.request_animation_frame();
        }
        spots.insert(member.key(), spot);
    }
    spots
}

impl TeamView {
    fn rewinds(&self, at: Instant, cx: &App) -> Option<f32> {
        let film = self.film.as_ref()?;
        let is_moving = self.line.moves(at) && !cx.reduce_motion();
        is_moving.then(|| self.line.towards(film.share_of_the_whole(at), at))
    }

    fn picture_now(
        &mut self,
        live: &Rc<Picture>,
        at: Instant,
        cx: &App,
    ) -> Option<(Rc<Picture>, Rc<Picture>)> {
        self.end_the_film_at_its_end(at);
        let Some(film) = &self.film else {
            self.seen.meet(live, at);
            return Some((Rc::clone(live), Rc::clone(live)));
        };
        let picture = match self.rewinds(at, cx) {
            Some(share) => film.picture_at(share)?,
            None => film.reel.picture(film.at(at))?,
        };
        let has_not_left = self.rewinds(at, cx).is_some_and(|share| share >= 1.0);
        let is_at_the_end = film.is_over(at) || has_not_left;
        let picture = match is_at_the_end && live.main.ended().is_some() {
            true => picture.at_rest(),
            false => picture,
        };
        let picture = Rc::new(picture);
        let whole = film.whole.clone().unwrap_or_else(|| Rc::clone(&picture));
        Some((picture, whole))
    }

    pub(super) fn body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let at = now(cx);
        let is_still = cx.reduce_motion();
        let live = self.live(cx)?;
        let (picture, whole) = self.picture_now(&live, at, cx)?;
        let session = self.cockpit.read(cx).selected_session()?;
        let cast = Cast::of(&whole, &session.project_root);
        let is_a_film = self.film.is_some();
        let rewinds = self.rewinds(at, cx);
        let beside = match is_a_film {
            true => None,
            false => self.shown_beside(&picture, cx),
        };
        let cards = self.asks((&picture, &cast), beside, window, cx);
        let tools = self.tools_asked_for(&picture, cx);
        self.open_what_is_told((&live, &cast), &tools, beside, at);
        let look = self.look;
        let turn = self.chosen().seen(window, cx);
        let room = self.room_now().unwrap_or(Self::roomy_guess(window));
        let plan = match is_a_film {
            true => Plan::of_a_film(&whole, room, look.row()),
            false => Plan::of(&picture, room, look.row(), &self.kept_open),
        };
        self.lay_the_walk(plan.order(), window, cx);
        let story = match is_a_film {
            true => picture.at,
            false => ade_core::time::now(),
        };
        let scale = Scale::of(
            &picture,
            story,
            self.film
                .as_ref()
                .and_then(|film| film.reel.time_at(film.reel.length())),
        );
        let laid = Laid {
            whole: &whole,
            cast: &cast,
            plan: &plan,
            scale,
            lanes: lanes(look, room.width),
            look,
            turn,
        };
        let spots = spots(&mut self.sides, &laid, window, cx);
        let seen = match &self.film {
            Some(film) => Seen::Film {
                reel: &film.reel,
                at: film.at(at),
                from: film.from(),
                plays: film.plays() && rewinds.is_none(),
            },
            None => Seen::Live(&self.seen),
        };
        let eye = Eye::new(story, seen, at, is_still);
        let view = &*self;
        let around = Around {
            picture: &picture,
            whole: &whole,
            cast: &cast,
            tools: &tools,
            beside,
            found: who_concludes(&picture),
            plan: &plan,
            scale,
            lanes: laid.lanes,
            spots: &spots,
            eye: &eye,
            turn,
            look,
            rewinds,
            fresh: view.line.words(at),
            before: view.before.as_deref().filter(|_| !is_a_film && !is_still),
        };
        let page = view.member.and_then(|key| {
            let team = view.cockpit.read(cx).team()?;
            view.page((team, key), (&picture, &cast), &eye, cx)
        });
        let body = page.unwrap_or_else(|| view.list(&around, &live, window, cx));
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
            .children(cards);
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
        v_flex()
            .size_full()
            .child(self.head(around, live, window, cx))
            .children(self.found((live, around.cast), window, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.watch_the_room())
                    .child(self.tree(around, window, cx)),
            )
            .into_any_element()
    }
}
