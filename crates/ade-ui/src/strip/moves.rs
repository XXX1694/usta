use std::time::{Duration, Instant};

use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, TestSupportExt, Window, div};

use super::Strip;
use super::pills::{Pill, is_chosen};
use crate::ids;
use crate::look::{ActiveLook as _, Material};
use crate::motion::{self, Spread};
use crate::sidebar::{Block, Placed as _, Stay};
use crate::surface::Plates;
use crate::tokens::motion::{WORDS_COME, WORDS_GO};
use crate::tokens::strip as measure;

const NEAR: f32 = 5.;

fn is_near(way: Pixels, slot: Pixels) -> bool {
    way <= slot * NEAR
}

fn faded(passed: Duration) -> f32 {
    let gone = passed.as_secs_f32() / WORDS_GO.as_secs_f32();
    let come = passed.saturating_sub(WORDS_GO).as_secs_f32() / WORDS_COME.as_secs_f32();
    match passed < WORDS_GO {
        true => 1.0 - gone,
        false => come.min(1.0),
    }
}

fn natural(pills: &[Pill]) -> Pixels {
    let widths = pills
        .iter()
        .fold(Pixels::ZERO, |all, pill| all + pill.width);
    widths + measure::BETWEEN * pills.len().saturating_sub(1) as f32
}

fn stands_at(left: Pixels, width: Pixels) -> gpui_kit::Div {
    div()
        .absolute()
        .top_0()
        .left(left)
        .w(width)
        .h(measure::PILL)
        .rounded_full()
}

impl Strip {
    fn settle_rooms(&mut self, pills: Vec<Pill>, cx: &App) {
        let view = self.cockpit.read(cx);
        let moves = !view.is_reading_the_store() && !cx.reduce_motion();
        self.rooms.settle(pills, moves, motion::now(cx));
    }

    fn plate_under(&mut self, window: &Window, cx: &App) -> Option<AnyElement> {
        let now = motion::now(cx);
        let view = self.cockpit.read(cx);
        let mut on = None;
        for (pill, left) in self.rooms.seen(now) {
            if is_chosen(view, pill.session.id) {
                let travel = self.rooms.travel(pill.session.id);
                let from = travel.map_or(left, |travel| travel.top(now));
                on = Some((
                    pill.session.id,
                    Spread {
                        from,
                        long: pill.width,
                    },
                ));
            }
        }
        let travels = on.is_some_and(|(place, _)| self.rooms.travel(place).is_some());
        let moves = !view.is_reading_the_store() && !cx.reduce_motion();
        self.plate.follow(on, |_| moves, now);
        if self.plate.is_gliding() {
            motion::ask_frame(window, cx);
        }
        let Spread { from, long } = self.plate.seen().filter(|_| !travels)?;
        let plate = div()
            .id(ids::STRIP_PLATE)
            .absolute()
            .top_0()
            .left(from)
            .w(long)
            .h(measure::PILL)
            .rounded_full()
            .bg(Plates::of_chrome(cx).chosen)
            .test_support();
        Some(plate.into_any_element())
    }

    fn wears(&self, pill: &Pill, cx: &App) -> bool {
        is_chosen(self.cockpit.read(cx), pill.session.id)
            && self.rooms.travel(pill.session.id).is_some()
    }

    fn draw(
        &mut self,
        block: &Block<Pill>,
        now: Instant,
        drawn: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = match block.stay {
            Stay::Stands => {
                drawn.extend(
                    block
                        .lines
                        .iter()
                        .map(|pill| self.pill(pill, false, window, cx)),
                );
                return;
            }
            Stay::Comes(_) => true,
            Stay::Leaves(_) | Stay::Moves(_) => false,
        };
        if !block.stay.is_over(now) {
            motion::ask_frame(window, cx);
        }
        if matches!(block.stay, Stay::Moves(_)) {
            let left = natural(&block.lines) * block.stay.share(now);
            drawn.push(
                div()
                    .flex_none()
                    .w(left)
                    .h(measure::PILL)
                    .into_any_element(),
            );
            return;
        }
        let body: Vec<AnyElement> = block
            .lines
            .iter()
            .map(|pill| {
                let place = pill.place();
                let elsewhere = !open && self.rooms.stands(|other| other.place() == place);
                match elsewhere || self.rooms.travel(place).is_some() {
                    true => div()
                        .flex_none()
                        .w(pill.width)
                        .h(measure::PILL)
                        .into_any_element(),
                    false => self.pill(pill, false, window, cx),
                }
            })
            .collect();
        drawn.push(
            h_flex()
                .flex_none()
                .gap(measure::BETWEEN)
                .w(natural(&block.lines) * block.stay.share(now))
                .h(measure::PILL)
                .overflow_hidden()
                .children(body)
                .into_any_element(),
        );
    }

    fn travellers(
        &mut self,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let going: Vec<(Pill, Pixels, Pixels, Duration, Pixels, Pixels)> = self
            .rooms
            .travellers()
            .map(|(pill, travel)| {
                (
                    pill.clone(),
                    travel.top(now),
                    travel.way(),
                    travel.passed(now),
                    travel.begins(),
                    travel.ends(),
                )
            })
            .collect();
        let ground = cx.look().glass.solid(Material::Chrome);
        going
            .into_iter()
            .map(|(pill, top, way, passed, begins, ends)| {
                motion::ask_frame(window, cx);
                let wears = self.wears(&pill, cx);
                let row = self.pill(&pill, wears, window, cx);
                let slot = pill.room();
                let near = is_near(way, slot);
                let left = match near {
                    true => top,
                    false if passed < WORDS_GO => begins,
                    false => ends,
                };
                let place = match near {
                    true => stands_at(left, pill.width).bg(ground),
                    false => stands_at(left, pill.width),
                };
                let shown = match near {
                    true => 1.0,
                    false => faded(passed),
                };
                place.opacity(shown).child(row).into_any_element()
            })
            .collect()
    }

    pub(super) fn lane(
        &mut self,
        pills: Vec<Pill>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.settle_rooms(pills, cx);
        self.rooms.held().next()?;
        let now = motion::now(cx);
        let plate = self.plate_under(window, cx);
        let mut drawn = Vec::new();
        for block in self.rooms.blocks() {
            self.draw(&block, now, &mut drawn, window, cx);
        }
        drawn.extend(self.travellers(now, window, cx));
        let lane = div()
            .relative()
            .h(measure::PILL)
            .children(plate)
            .child(h_flex().gap(measure::BETWEEN).h_full().children(drawn));
        Some(lane.into_any_element())
    }
}
