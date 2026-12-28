use std::time::{Duration, Instant};

use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Pixels, TestSupportExt, Window, div};

use super::lines::{Line, Place};
use super::room::{Block, Placed as _};
use super::stay::{Stay, Travel};
use super::{Sidebar, ids};
use crate::look::{ActiveLook as _, Material};
use crate::motion::{self, Reveal, opened};
use crate::tokens::motion::{OPENS, WORDS_COME, WORDS_GO};
use crate::tokens::{radius, size, space};

const NEAR: f32 = 5.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plated {
    No,
    Beneath,
    Own,
}

impl Plated {
    pub(super) fn is_selected(self) -> bool {
        self != Self::No
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Spread {
    top: Pixels,
    height: Pixels,
}

#[derive(Default)]
pub(super) struct Plate {
    on: Option<Place>,
    seen: Option<Spread>,
    glides: Option<(Spread, Instant)>,
}

fn is_near(way: Pixels) -> bool {
    way <= size::ROW_TWO * NEAR
}

impl Plate {
    fn follow(&mut self, now_on: Option<(Place, Spread)>, moves: bool, now: Instant) {
        let Some((place, to)) = now_on else {
            *self = Self::default();
            return;
        };
        if self.on != Some(place) {
            let from = self
                .seen
                .filter(|from| moves && is_near((from.top - to.top).abs()));
            self.glides = from.map(|from| (from, now));
            self.on = Some(place);
        }
        self.glides = self
            .glides
            .filter(|(_, since)| now.saturating_duration_since(*since) < OPENS);
        self.seen = Some(match self.glides {
            Some((from, since)) => {
                let left = 1.0 - opened(now.saturating_duration_since(since));
                Spread {
                    top: to.top + (from.top - to.top) * left,
                    height: to.height + (from.height - to.height) * left,
                }
            }
            None => to,
        });
    }
}

fn faded(passed: Duration) -> f32 {
    let gone = passed.as_secs_f32() / WORDS_GO.as_secs_f32();
    let come = passed.saturating_sub(WORDS_GO).as_secs_f32() / WORDS_COME.as_secs_f32();
    match passed < WORDS_GO {
        true => 1.0 - gone,
        false => come.min(1.0),
    }
}

fn stands_at(top: Pixels, height: Pixels) -> Div {
    div()
        .absolute()
        .top(top)
        .left(space::S2)
        .right(space::S2)
        .h(height)
        .rounded(radius::MD)
}

impl Sidebar {
    pub(super) fn list(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut lines = self.lines(cx);
        self.name_them(&mut lines, window, cx);
        self.walk_along(&lines, window, cx);
        let is_reading = self.cockpit.read(cx).is_reading_the_store();
        let (moves, now) = (!is_reading && !cx.reduce_motion(), motion::now(cx));
        self.rooms.settle(lines, moves, now);
        let plate = self.plate(moves, now, window, cx);
        let mut drawn: Vec<AnyElement> = plate.into_iter().collect();
        for block in self.rooms.blocks() {
            self.draw(&block, now, &mut drawn, window, cx);
        }
        drawn.extend(self.travellers(now, window, cx));
        drawn
    }

    fn plate(
        &mut self,
        moves: bool,
        now: Instant,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        let selected = self.rooms.seen(now);
        let selected = selected.filter(|(line, _)| line.is_selected(view)).last();
        let on = selected.map(|(line, top)| {
            let travel = self.rooms.travel(line.place());
            let top = travel.map_or(top, |travel| travel.top(now));
            let height = line.height();
            (line.place(), Spread { top, height })
        });
        let travels = on.is_some_and(|(place, _)| self.rooms.travel(place).is_some());
        self.plate.follow(on, moves, now);
        if self.plate.glides.is_some() {
            window.request_animation_frame();
        }
        let Spread { top, height } = self.plate.seen.filter(|_| !travels)?;
        let plate = stands_at(top, height).id(ids::SIDEBAR_PLATE);
        let plate = plate.bg(cx.look().glass.plate_lit).test_support();
        Some(plate.into_any_element())
    }

    fn plated(&self, line: &Line, cx: &App) -> Plated {
        let is_selected = line.is_selected(self.cockpit.read(cx));
        match (is_selected, self.rooms.travel(line.place())) {
            (false, _) => Plated::No,
            (true, None) => Plated::Beneath,
            (true, Some(_)) => Plated::Own,
        }
    }

    fn drawn(&self, line: &Line, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.line(line, self.plated(line, cx), window, cx)
    }

    fn draw(
        &self,
        block: &Block<Line>,
        now: Instant,
        drawn: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (open, since) = match block.stay {
            Stay::Stands => {
                drawn.extend(block.lines.iter().map(|line| self.drawn(line, window, cx)));
                return;
            }
            Stay::Comes(since) => (true, since),
            Stay::Leaves(since) | Stay::Moves(since) => (false, since),
        };
        let natural = |lines: &[Line]| {
            let heights = lines.iter().map(Line::height);
            heights.fold(Pixels::ZERO, |total, height| total + height)
        };
        if matches!(block.stay, Stay::Moves(_)) {
            let left = natural(&block.lines) * block.stay.share(now);
            drawn.push(div().flex_none().h(left).into_any_element());
            window.request_animation_frame();
            return;
        }
        let reveal = Reveal::new(&ids::SIDEBAR_GROUPS.into(), open, Some(since), window, cx);
        let body: Vec<AnyElement> = block
            .lines
            .iter()
            .map(|line| {
                let place = line.place();
                let is_elsewhere = !open && self.rooms.stands(|other| other.place() == place);
                match is_elsewhere || self.rooms.travel(place).is_some() {
                    true => div().flex_none().h(line.height()).into_any_element(),
                    false => self.drawn(line, window, cx),
                }
            })
            .collect();
        drawn.push(reveal.clip(v_flex().w_full().children(body), natural(&block.lines)));
    }

    fn travellers(
        &self,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let travellers: Vec<(Line, Travel<Place>)> = self
            .rooms
            .travellers()
            .map(|(line, travel)| (line.clone(), *travel))
            .collect();
        let ground = cx.look().glass.solid(Material::Chrome);
        let travellers = travellers.into_iter().map(|(line, travel)| {
            window.request_animation_frame();
            let row = self.drawn(&line, window, cx);
            let passed = travel.passed(now);
            let place = match is_near(travel.way()) {
                true => stands_at(travel.top(now), line.height()).bg(ground),
                false if passed < WORDS_GO => stands_at(travel.begins(), line.height()),
                false => stands_at(travel.ends(), line.height()),
            };
            let shown = match is_near(travel.way()) {
                true => 1.0,
                false => faded(passed),
            };
            place.opacity(shown).child(row).into_any_element()
        });
        travellers.collect()
    }
}
