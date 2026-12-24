use std::collections::HashMap;
use std::time::Instant;

use gpui_kit::App;

use super::plan::Key;
use super::scale::Lanes;
use crate::motion::{now, opened};
use crate::tokens::motion::OPENS;
use crate::tokens::{size, team};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub(super) dot: f32,
    pub(super) name: f32,
    pub(super) wide: f32,
}

pub(super) struct Named {
    pub(super) key: Key,
    pub(super) wide: f32,
    pub(super) asks: bool,
}

#[derive(Clone, Copy, Debug)]
struct Lead {
    asks: bool,
    since: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Leads(HashMap<Key, Lead>);

impl Spot {
    pub(super) fn ink_of_the_dot(self) -> f32 {
        let free = self.name - self.dot - f32::from(size::DOT);
        (free / team::BY_THE_DOT).clamp(0.0, 1.0)
    }
}

fn room_for_the_dot() -> f32 {
    f32::from(size::DOT) + team::BY_THE_DOT
}

fn place(bar_starts: f32, wide: f32, asks: f32, lanes: Lanes) -> Spot {
    let lead = room_for_the_dot() * asks;
    let last = lanes.right - team::BAR_PAD - lead - wide;
    let dot = (bar_starts + team::BAR_PAD).min(last).max(lanes.left);
    Spot {
        dot,
        name: dot + lead,
        wide,
    }
}

impl Leads {
    pub(super) fn forget(&mut self) {
        self.0.clear();
    }

    pub(super) fn spot(
        &mut self,
        named: &Named,
        bar_starts: f32,
        lanes: Lanes,
        is_seen: bool,
        cx: &App,
    ) -> (Spot, bool) {
        let at = now(cx);
        let asks = named.asks;
        let settled = Lead { asks, since: None };
        let lead = self.0.entry(named.key).or_insert(settled);
        if lead.asks != asks {
            let moves = is_seen && !cx.reduce_motion();
            *lead = Lead {
                asks,
                since: moves.then_some(at),
            };
        }
        let passed = lead.since.map(|since| at.saturating_duration_since(since));
        let passed = passed.filter(|passed| *passed < OPENS);
        let share = passed.map_or(1.0, opened);
        let share = if asks { share } else { 1.0 - share };
        let spot = place(bar_starts, named.wide, share, lanes);
        (spot, passed.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANES: Lanes = Lanes {
        left: 8.0,
        right: 408.0,
    };

    #[test]
    fn a_name_starts_with_its_bar_and_never_leaves_the_lanes() {
        let at = |bar_starts: f32| place(bar_starts, 60.0, 0.0, LANES).name;
        assert_eq!(at(100.0), 100.0 + team::BAR_PAD);
        let last = LANES.right - team::BAR_PAD - 60.0;
        assert_eq!(at(405.0), last, "an agent that has only just come");
        assert_eq!(
            at(last - team::BAR_PAD),
            last,
            "it goes over without a jump"
        );
        assert_eq!(place(100.0, 900.0, 0.0, LANES).name, LANES.left);
    }

    #[test]
    fn who_asks_makes_room_for_its_dot_before_the_name() {
        let asks = place(100.0, 60.0, 1.0, LANES);
        assert_eq!(asks.dot, 100.0 + team::BAR_PAD);
        assert!(asks.name >= asks.dot + f32::from(size::DOT));
        let at_the_end = place(405.0, 60.0, 1.0, LANES);
        assert!(at_the_end.name + 60.0 <= LANES.right);
    }

    #[test]
    fn the_dot_is_seen_only_where_no_letter_stands() {
        let ink = |asks: f32| place(100.0, 60.0, asks, LANES).ink_of_the_dot();
        assert_eq!((ink(0.0), ink(0.5), ink(1.0)), (0.0, 0.0, 1.0));
        assert!(ink(0.8) > 0.0 && ink(0.8) < 1.0);
    }
}
