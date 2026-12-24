use std::collections::HashMap;
use std::time::Instant;

use gpui_kit::App;

use super::look::{Icon, Look};
use super::plan::Key;
use super::scale::Lanes;
use crate::motion::{now, opened};
use crate::tokens::motion::OPENS;
use crate::tokens::{space, team};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub(super) icon: f32,
    pub(super) name: f32,
    pub(super) wide: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Within(usize),
    Before(usize),
    After(usize),
}

#[derive(Clone, Copy, Debug)]
struct Moved {
    from: Side,
    to: Side,
    since: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Sides(HashMap<Key, Moved>);

pub(super) struct Named {
    pub(super) key: Key,
    pub(super) wide: f32,
    pub(super) has_an_icon: bool,
}

const BY_THE_ICON: f32 = 6.0;

fn lead(named: &Named, look: Look) -> f32 {
    match look.icon() {
        Icon::InTheBar if named.has_an_icon => f32::from(team::SLOT) + BY_THE_ICON,
        _ => 0.0,
    }
}

fn side_of(bars: &[(f32, f32)], need: f32, left: f32) -> Side {
    let long = |bar: &(f32, f32)| bar.1 - bar.0;
    if let Some(at) = bars.iter().position(|bar| long(bar) >= need) {
        return Side::Within(at);
    }
    let longest = (0..bars.len()).max_by(|one, other| {
        let (one, other) = (long(&bars[*one]), long(&bars[*other]));
        one.total_cmp(&other)
    });
    let at = longest.unwrap_or_default();
    match bars.get(at) {
        Some((from, _)) if from - need >= left => Side::Before(at),
        _ => Side::After(at),
    }
}

fn starts(side: Side, bars: &[(f32, f32)], need: f32) -> f32 {
    let pad = team::BAR_PAD;
    let of = |at: usize| bars.get(at).copied().unwrap_or_default();
    match side {
        Side::Within(at) => of(at).0 + pad,
        Side::Before(at) => of(at).0 - need + pad,
        Side::After(at) => of(at).1 + pad,
    }
}

impl Sides {
    pub(super) fn forget(&mut self) {
        self.0.clear();
    }

    pub(super) fn spot(
        &mut self,
        named: &Named,
        bars: &[(f32, f32)],
        (lanes, look): (Lanes, Look),
        is_seen: bool,
        cx: &App,
    ) -> (Spot, bool) {
        let lead = lead(named, look);
        let need = team::BAR_PAD * 2.0 + lead + named.wide;
        let wanted = side_of(bars, need, lanes.left);
        let at = now(cx);
        let moved = self.0.entry(named.key).or_insert(Moved {
            from: wanted,
            to: wanted,
            since: None,
        });
        if moved.to != wanted {
            *moved = Moved {
                from: moved.to,
                to: wanted,
                since: (is_seen && !cx.reduce_motion()).then_some(at),
            };
        }
        let passed = moved.since.map(|since| at.saturating_duration_since(since));
        let passed = passed.filter(|passed| *passed < OPENS);
        let share = passed.map_or(1.0, opened);
        let (from, to) = (starts(moved.from, bars, need), starts(moved.to, bars, need));
        let at = from + (to - from) * share;
        let spot = Spot {
            icon: match look.icon() {
                Icon::InTheBar => at,
                _ => f32::from(space::S2),
            },
            name: at + lead,
            wide: named.wide,
        };
        (spot, passed.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_stands_in_its_bar_or_beside_it_and_never_outside_the_lanes() {
        let need = 80.0;
        assert_eq!(side_of(&[(0.0, 200.0)], need, 0.0), Side::Within(0));
        assert_eq!(side_of(&[(300.0, 320.0)], need, 0.0), Side::Before(0));
        assert_eq!(side_of(&[(10.0, 30.0)], need, 0.0), Side::After(0));
        let twice = [(100.0, 110.0), (200.0, 300.0)];
        assert_eq!(side_of(&twice, need, 0.0), Side::Within(1));
        assert_eq!(starts(Side::Before(0), &[(300.0, 320.0)], need), 228.0);
        assert_eq!(starts(Side::After(0), &[(10.0, 30.0)], need), 38.0);
    }
}
