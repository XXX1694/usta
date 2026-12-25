use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{Party, Word, WordKind};
use ade_draw::Point as Spot;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Hsla, Pixels, div};

use super::around::Around;
use super::paint::{Mark, line, sketch};
use super::plan::{Key, Place, Row};
use super::who::wire;
use crate::drawing::trimmed;
use crate::tokens::{space, team};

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
    flights: Vec<Flight>,
    places: Places,
    half: f32,
    root: f32,
    quiet: Hsla,
    bright: Hsla,
}

type Spots = HashMap<Place, Spot>;

impl Net {
    fn spots(&self, within: Bounds<Pixels>) -> Spots {
        let places = self.places.borrow();
        let spots = self.knots.iter().filter_map(|knot| {
            let row = places.get(&knot.place)?;
            let x =
                f32::from(space::S2 + team::SLOT / 2.) + knot.depth as f32 * team::LANE.points();
            let middle = team::ROW.points().min(f32::from(row.size.height)) / 2.0;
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
        Spot::new(spot.x, spot.y + half + team::WIRE_AIR)
    }

    fn branch(&self, outer: Place, inner: Place, spots: &Spots) -> Option<Vec<Spot>> {
        let (from, to) = (*spots.get(&outer)?, *spots.get(&inner)?);
        Some(vec![
            self.below(outer, from),
            Spot::new(from.x, to.y),
            Spot::new(to.x - self.half - team::WIRE_AIR, to.y),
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
        (team::ROW.points() * team::WIRE_BEND).min(across)
    }

    fn family(&self, outer: Place, spots: &Spots) -> Vec<Mark> {
        let Some(from) = spots.get(&outer) else {
            return Vec::new();
        };
        let start = self.below(outer, *from);
        let own = self.knots.iter().filter(|knot| knot.outer == Some(outer));
        let own = own.filter_map(|knot| Some((knot, *spots.get(&knot.place)?)));
        let (settled, coming): (Vec<_>, Vec<_>) = own.partition(|(knot, _)| knot.came >= 1.0);
        let reach = |to: &Spot| to.x - self.half - team::WIRE_AIR;
        let turns_at = |to: &Spot| to.y - self.bend(reach(to) - start.x);
        let ends = settled.iter().map(|(_, to)| turns_at(to));
        let ends = ends.reduce(f32::max).unwrap_or(start.y);
        let mut marks = Vec::new();
        if ends > start.y {
            let trunk = vec![start, Spot::new(start.x, ends)];
            marks.push(line(trunk, 0.0, self.quiet));
        }
        for (_, to) in &settled {
            let bend = self.bend(reach(to) - start.x);
            let points = vec![
                Spot::new(start.x, to.y - bend),
                Spot::new(start.x, to.y),
                Spot::new(reach(to), to.y),
            ];
            marks.push(line(points, bend, self.quiet));
        }
        for (knot, to) in coming.iter().filter(|(knot, _)| knot.came > 0.0) {
            let whole = [
                Spot::new(start.x, ends.min(to.y)),
                Spot::new(start.x, to.y),
                Spot::new(reach(to), to.y),
            ];
            let bend = self.bend(reach(to) - start.x);
            marks.push(line(trimmed(&whole, knot.came), bend, self.quiet));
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
        let across = self.bend(team::LANE.points());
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
    let (half, root) = (team::SLOT / 2., team::ROOT / 2.);
    let net = Net {
        knots: knots.collect(),
        flights: flights.collect(),
        places: Rc::clone(places),
        half: f32::from(half),
        root: f32::from(root),
        quiet: wire(cx),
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
