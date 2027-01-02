use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, Window, div, px};

use super::flow::Flow;
use super::lanes::{Lane, Lay};
use super::sections::{Item, Place};
use crate::look::{ActiveLook as _, Material};
use crate::motion::opened;
use crate::sidebar::Placed as _;
use crate::tokens::motion::{OPENS, WORDS_COME, WORDS_GO};
use crate::tokens::{home, island};
use crate::{ids, motion};

const NEAR: f32 = 5.;

#[derive(Clone, Debug, Default)]
pub(super) struct Stood {
    spots: HashMap<Place, Spot>,
    lanes: HashMap<Place, Lane>,
    going: HashMap<Place, Going>,
}

#[derive(Clone, Copy, Debug)]
struct Spot {
    left: Pixels,
    top: Pixels,
    width: Pixels,
    height: Pixels,
}

#[derive(Clone, Copy, Debug)]
struct Going {
    from: Spot,
    to: Spot,
    since: Instant,
}

impl Spot {
    fn mix(self, to: Self, share: f32) -> Self {
        Self {
            left: mix(self.left, to.left, share),
            top: mix(self.top, to.top, share),
            width: mix(self.width, to.width, share),
            height: mix(self.height, to.height, share),
        }
    }

    fn way(self, to: Self) -> Pixels {
        let across = self.left - to.left;
        let down = self.top - to.top;
        px((f32::from(across).hypot(f32::from(down))).abs())
    }

    fn beside(self, to: Self) -> bool {
        (self.left - to.left).abs() > home::HAIR
    }
}

impl Going {
    fn passed(self, now: Instant) -> Duration {
        now.saturating_duration_since(self.since)
    }

    fn is_over(self, now: Instant) -> bool {
        self.passed(now) >= OPENS
    }

    fn near(self) -> bool {
        self.from.beside(self.to)
            || self.from.way(self.to) <= (home::ISLAND.px() + island::GAP) * NEAR
    }

    fn at(self, now: Instant) -> Spot {
        let passed = self.passed(now);
        match self.near() {
            true => self.from.mix(self.to, opened(passed)),
            false if passed < WORDS_GO => self.from,
            false => self.to,
        }
    }

    fn shown(self, now: Instant) -> f32 {
        match self.near() {
            true => 1.0,
            false => faded(self.passed(now)),
        }
    }
}

fn mix(from: Pixels, to: Pixels, share: f32) -> Pixels {
    from + (to - from) * share
}

fn faded(passed: Duration) -> f32 {
    let gone = passed.as_secs_f32() / WORDS_GO.as_secs_f32();
    let come = passed.saturating_sub(WORDS_GO).as_secs_f32() / WORDS_COME.as_secs_f32();
    match passed < WORDS_GO {
        true => 1.0 - gone,
        false => come.min(1.0),
    }
}

fn highs(items: &[Item], needs_lead: Pixels) -> [Pixels; 3] {
    let mut high = [needs_lead, Pixels::ZERO, Pixels::ZERO];
    for item in items {
        high[item.lane().at()] += item.room();
    }
    high
}

fn origin(lay: &Lay, lane: Lane, high: [Pixels; 3]) -> (Pixels, Pixels) {
    let needs = lay.width(Lane::Needs);
    let working = lay.width(Lane::Working);
    match (lay.across, lane) {
        (_, Lane::Needs) => (Pixels::ZERO, Pixels::ZERO),
        (3, Lane::Working) => (needs + lay.gap, Pixels::ZERO),
        (3, Lane::Ready) => (needs + lay.gap + working + lay.gap, Pixels::ZERO),
        (2, Lane::Working) => (needs + lay.gap, Pixels::ZERO),
        (2, Lane::Ready) => (needs + lay.gap, high[Lane::Working.at()]),
        (_, Lane::Working) => (Pixels::ZERO, high[Lane::Needs.at()]),
        (_, Lane::Ready) => (
            Pixels::ZERO,
            high[Lane::Needs.at()] + high[Lane::Working.at()],
        ),
    }
}

fn spots(items: &[Item], lay: &Lay, needs_lead: Pixels) -> HashMap<Place, Spot> {
    let high = highs(items, needs_lead);
    let mut down = [needs_lead, Pixels::ZERO, Pixels::ZERO];
    let mut spots = HashMap::new();
    for item in items {
        let lane = item.lane();
        let (left, top) = origin(lay, lane, high);
        let at = Spot {
            left,
            top: top + down[lane.at()],
            width: lay.width(lane),
            height: item.tall(),
        };
        spots.insert(item.place(), at);
        down[lane.at()] += item.room();
    }
    spots
}

fn kept(window: &mut Window, cx: &mut App) -> Entity<Stood> {
    window.use_keyed_state(ids::HOME_STOOD, cx, |_, _| Stood::default())
}

impl Flow<'_> {
    pub(super) fn needs_lead(&self, cx: &App) -> Pixels {
        home::CAPSULE.px() + island::GAP + self.held.read(cx).stood()
    }

    pub(super) fn travelling(
        &self,
        items: &[Item],
        window: &mut Window,
        cx: &mut App,
    ) -> HashSet<Place> {
        let dest = spots(items, &self.lay, self.needs_lead(cx));
        let lanes: HashMap<Place, Lane> = items
            .iter()
            .map(|item| (item.place(), item.lane()))
            .collect();
        let stood = kept(window, cx);
        let now = motion::now(cx);
        let moves = !cx.reduce_motion();
        stood.update(cx, |stood, _| {
            stood
                .going
                .retain(|place, going| dest.contains_key(place) && moves && !going.is_over(now));
            for (place, to) in &dest {
                if let Some(going) = stood.going.get_mut(place) {
                    going.to = *to;
                    continue;
                }
                let Some(from) = stood.spots.get(place).copied() else {
                    continue;
                };
                let was = stood.lanes.get(place).copied();
                let lane = lanes.get(place).copied();
                if moves && was.is_some() && was != lane {
                    stood.going.insert(
                        *place,
                        Going {
                            from,
                            to: *to,
                            since: now,
                        },
                    );
                }
            }
            stood.spots = dest;
            stood.lanes = lanes;
            for (place, going) in &stood.going {
                stood.spots.insert(*place, going.at(now));
            }
        });
        stood.read(cx).going.keys().copied().collect()
    }

    pub(super) fn travellers(
        &self,
        items: &[Item],
        travelling: &HashSet<Place>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        if travelling.is_empty() {
            return Vec::new();
        }
        let stood = kept(window, cx);
        let now = motion::now(cx);
        let ground = cx.look().glass.solid(Material::Card);
        let going: Vec<(Item, Going)> = {
            let stood = stood.read(cx);
            items
                .iter()
                .filter_map(|item| {
                    let going = *stood.going.get(&item.place())?;
                    Some((item.clone(), going))
                })
                .collect()
        };
        going
            .into_iter()
            .enumerate()
            .map(|(copy, (item, going))| {
                motion::ask_frame(window, cx);
                let at = going.at(now);
                let row = self.drawn(&item, window, cx);
                div()
                    .id((ids::HOME_TRAVELLER, copy))
                    .absolute()
                    .left(at.left)
                    .top(at.top)
                    .w(at.width)
                    .h(at.height)
                    .bg(ground)
                    .opacity(going.shown(now))
                    .child(row)
                    .into_any_element()
            })
            .collect()
    }
}
