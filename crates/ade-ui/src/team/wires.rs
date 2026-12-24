use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ade_core::{Party, Standing, Word, WordKind};
use ade_draw::Point as Spot;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Hsla, Pixels, div};

use super::around::Around;
use super::paint::{Mark, line, sketch};
use super::plan::{Key, Place, Row};
use super::who::wire;
use crate::drawing::trimmed;
use crate::tokens::{mix, space, team};

const AIR: f32 = 3.0;

pub(super) type Places = Rc<RefCell<HashMap<Place, Bounds<Pixels>>>>;

fn travels(word: &Word) -> Option<(Key, Key)> {
    let key = |party: &Party| match party {
        Party::Main => Some(None),
        Party::Member(key) => Some(Some(*key)),
        Party::You | Party::Stranger(_) => None,
    };
    matches!(word.kind, WordKind::Message | WordKind::Report).then_some(())?;
    Some((key(&word.from)?, key(&word.to)?))
}

struct Knot {
    place: Place,
    outer: Option<Place>,
    depth: usize,
    came: f32,
}

struct Flight {
    from: Place,
    to: Place,
    share: f32,
}

struct Net {
    knots: Vec<Knot>,
    live: HashSet<Place>,
    flights: Vec<Flight>,
    places: Places,
    row: f32,
    half: f32,
    root: f32,
    quiet: Hsla,
    alive: Hsla,
    bright: Hsla,
}

type Spots = HashMap<Place, Spot>;

impl Net {
    fn spots(&self, within: Bounds<Pixels>) -> Spots {
        let places = self.places.borrow();
        let spots = self.knots.iter().filter_map(|knot| {
            let row = places.get(&knot.place)?;
            let x = f32::from(space::S2 + team::SLOT / 2.) + knot.depth as f32 * team::LANE;
            let middle = self.row.min(f32::from(row.size.height)) / 2.0;
            let y = f32::from(row.top() - within.top()) + middle;
            Some((knot.place, Spot::new(x, y)))
        });
        spots.collect()
    }

    fn outer(&self, place: Place) -> Option<Place> {
        self.knots.iter().find(|knot| knot.place == place)?.outer
    }

    fn below(&self, place: Place, spot: Spot) -> Spot {
        let half = match place {
            Place::Member(None) => self.root,
            _ => self.half,
        };
        Spot::new(spot.x, spot.y + half + AIR)
    }

    fn branch(&self, outer: Place, inner: Place, spots: &Spots) -> Option<Vec<Spot>> {
        let (from, to) = (*spots.get(&outer)?, *spots.get(&inner)?);
        Some(vec![
            self.below(outer, from),
            Spot::new(from.x, to.y),
            Spot::new(to.x - self.half - AIR, to.y),
        ])
    }

    fn way(&self, flight: &Flight, spots: &Spots) -> Option<Vec<Spot>> {
        if self.outer(flight.to) == Some(flight.from) {
            return self.branch(flight.from, flight.to, spots);
        }
        let mut out = self.branch(self.outer(flight.from)?, flight.from, spots)?;
        out.reverse();
        if self.outer(flight.from) == Some(flight.to) {
            return Some(out);
        }
        out.truncate(2);
        let inward = self.branch(self.outer(flight.to)?, flight.to, spots)?;
        out.extend(inward.into_iter().skip(1));
        Some(out)
    }

    fn bend(&self, across: f32) -> f32 {
        (self.row * team::WIRE_BEND).min(across)
    }

    fn family(&self, outer: Place, spots: &Spots) -> Vec<Mark> {
        let Some(from) = spots.get(&outer) else {
            return Vec::new();
        };
        let start = self.below(outer, *from);
        let own = self.knots.iter().filter(|knot| knot.outer == Some(outer));
        let own = own.filter_map(|knot| Some((knot, *spots.get(&knot.place)?)));
        let (settled, coming): (Vec<_>, Vec<_>) = own.partition(|(knot, _)| knot.came >= 1.0);
        let is_live = |knot: &Knot| self.live.contains(&knot.place);
        let reach = |to: &Spot| to.x - self.half - AIR;
        let turns_at = |to: &Spot| to.y - self.bend(reach(to) - start.x);
        let lowest = |only_live: bool| {
            let ends = settled
                .iter()
                .filter(|(knot, _)| !only_live || is_live(knot));
            ends.map(|(_, to)| turns_at(to)).reduce(f32::max)
        };
        let mut marks = Vec::new();
        let mut trunk = |from: f32, to: f32, ink: Hsla| {
            if to > from {
                let points = vec![Spot::new(start.x, from), Spot::new(start.x, to)];
                marks.push(line(points, 0.0, ink));
            }
        };
        let alive_to = lowest(true).unwrap_or(start.y);
        let ends = lowest(false).unwrap_or(start.y);
        trunk(start.y, alive_to, self.alive);
        trunk(alive_to, ends, self.quiet);
        for (knot, to) in &settled {
            let bend = self.bend(reach(to) - start.x);
            let points = vec![
                Spot::new(start.x, to.y - bend),
                Spot::new(start.x, to.y),
                Spot::new(reach(to), to.y),
            ];
            let ink = if is_live(knot) {
                self.alive
            } else {
                self.quiet
            };
            marks.push(line(points, bend, ink));
        }
        for (knot, to) in coming.iter().filter(|(knot, _)| knot.came > 0.0) {
            let whole = [
                Spot::new(start.x, ends.min(to.y)),
                Spot::new(start.x, to.y),
                Spot::new(reach(to), to.y),
            ];
            let bend = self.bend(reach(to) - start.x);
            marks.push(line(trimmed(&whole, knot.came), bend, self.alive));
        }
        marks
    }

    fn light(&self, flight: &Flight, spots: &Spots) -> Option<Mark> {
        let way = self.way(flight, spots)?;
        let ahead = flight.share * (1.0 + team::LIGHT_SHARE);
        let mut lit = trimmed(&way, ahead.min(1.0));
        let whole: f32 = lit.windows(2).map(|pair| pair[0].from(pair[1])).sum();
        let behind = (ahead - team::LIGHT_SHARE).max(0.0) / ahead.clamp(f32::EPSILON, 1.0);
        lit.reverse();
        let kept = trimmed(&lit, 1.0 - behind.min(1.0));
        let across = self.bend(team::LANE);
        (whole > 1.0).then(|| line(kept, across, self.bright))
    }

    fn marks(&self, within: Bounds<Pixels>) -> Vec<Mark> {
        let spots = self.spots(within);
        let mut outers: Vec<Place> = Vec::new();
        for outer in self.knots.iter().filter_map(|knot| knot.outer) {
            if !outers.contains(&outer) {
                outers.push(outer);
            }
        }
        let families = outers.into_iter();
        let mut marks: Vec<Mark> = families
            .flat_map(|outer| self.family(outer, &spots))
            .collect();
        let flights = self.flights.iter();
        marks.extend(flights.filter_map(|flight| self.light(flight, &spots)));
        marks
    }
}

fn on_the_way(around: &Around<'_>) -> HashSet<Place> {
    let everyone = around.picture.members.iter();
    let busy = everyone.filter(|it| matches!(it.standing(), Standing::Starts | Standing::Works));
    let mut live = HashSet::new();
    for member in busy {
        let mut next = member.key();
        while let Some(key) = next
            && live.insert(Place::Member(Some(key)))
        {
            next = around
                .picture
                .who(Some(key))
                .and_then(ade_core::team::Member::launched_by);
        }
    }
    live
}

pub(super) fn wires(around: &Around<'_>, places: &Places, cx: &App) -> Option<impl IntoElement> {
    if around.turn.tree <= 0.0 {
        return None;
    }
    let rows = &around.plan.rows;
    let seen: Vec<Place> = rows.iter().map(Row::place).collect();
    let stands_for = |key: Key| {
        let own = Place::Member(key);
        if seen.contains(&own) {
            return Some(own);
        }
        let under = around.picture.who(key)?.launched_by();
        Some(Place::Done(under)).filter(|fold| seen.contains(fold))
    };
    let knots = rows.iter().map(|row| Knot {
        place: row.place(),
        outer: match row {
            Row::Member { member, .. } if member.is_main() => None,
            Row::Member { member, .. } => Some(Place::Member(member.launched_by())),
            Row::Done { under, .. } => Some(Place::Member(*under)),
            Row::More { .. } => None,
        },
        depth: row.depth(),
        came: match row {
            Row::Member { member, .. } => around.eye.came(member).line,
            _ => 1.0,
        },
    });
    let flights = around.picture.words.iter().filter_map(|word| {
        let (from, to) = travels(word)?;
        let share = around.eye.run(word.id(), word.at, team::TRAVEL);
        (share < 1.0).then_some(())?;
        Some(Flight {
            from: stands_for(from)?,
            to: stands_for(to)?,
            share,
        })
    });
    let theme = cx.theme();
    let (half, root) = match around.look.wears_its_state() {
        true => (team::RING_WORN / 2., team::RING_WORN / 2.),
        false => (team::SLOT / 2., team::ROOT / 2.),
    };
    let net = Net {
        knots: knots.collect(),
        live: on_the_way(around),
        flights: flights.collect(),
        places: Rc::clone(places),
        row: around.plan.row,
        half: f32::from(half),
        root: f32::from(root),
        quiet: wire(),
        alive: mix(wire(), theme.ring, team::WIRE_LIVE),
        bright: theme.foreground,
    };
    let drawn = sketch(move |bounds| net.marks(bounds));
    Some(
        div()
            .absolute()
            .inset_0()
            .opacity(around.turn.tree)
            .child(drawn),
    )
}
