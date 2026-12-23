use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{Party, Word, WordKind};
use ade_draw::Point as Spot;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Hsla, Pixels};

use super::around::Around;
use super::bars::{bend_ink, came_back};
use super::paint::{Mark, line, on_the_way, sketch};
use super::plan::{Key, Place, Row};
use crate::drawing::trimmed;
use crate::tokens::{size, space, team};

const UNDER_A_SIGN: f32 = 11.0;
const HALF_A_SIGN: f32 = 9.0;

pub(super) type Places = Rc<RefCell<HashMap<Place, Bounds<Pixels>>>>;

pub(super) fn travels(word: &Word) -> Option<(Key, Key)> {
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
    ink: Hsla,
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
    middle: f32,
    trunk: Hsla,
    bright: Hsla,
}

impl Net {
    fn spots(&self, within: Bounds<Pixels>) -> HashMap<Place, Spot> {
        let places = self.places.borrow();
        let spots = self.knots.iter().filter_map(|knot| {
            let row = places.get(&knot.place)?;
            let x = f32::from(space::S2 + team::SLOT / 2.) + knot.depth as f32 * team::LANE;
            let y = f32::from(row.top() - within.top()) + self.middle;
            Some((knot.place, Spot::new(x, y)))
        });
        spots.collect()
    }

    fn outer(&self, place: Place) -> Option<Place> {
        self.knots.iter().find(|knot| knot.place == place)?.outer
    }

    fn way(&self, flight: &Flight, spots: &HashMap<Place, Spot>) -> Option<Vec<Spot>> {
        let branch = |outer: Place, inner: Place| -> Option<Vec<Spot>> {
            let (from, to) = (*spots.get(&outer)?, *spots.get(&inner)?);
            Some(vec![
                Spot::new(from.x, from.y + UNDER_A_SIGN),
                Spot::new(from.x, to.y),
                Spot::new(to.x - HALF_A_SIGN, to.y),
            ])
        };
        if self.outer(flight.to) == Some(flight.from) {
            return branch(flight.from, flight.to);
        }
        let mut out = branch(self.outer(flight.from)?, flight.from)?;
        out.reverse();
        if self.outer(flight.from) == Some(flight.to) {
            return Some(out);
        }
        out.truncate(2);
        let inward = branch(self.outer(flight.to)?, flight.to)?;
        out.extend(inward.into_iter().skip(1));
        Some(out)
    }

    fn grows(&self, starts: f32, bend: Vec<Spot>, knot: &Knot) -> Vec<Mark> {
        let down = (bend[0].y - starts).max(0.0);
        let across = bend[0].from(bend[1]) + bend[1].from(bend[2]);
        let drawn = (down + across) * knot.came;
        let trunk = vec![
            Spot::new(bend[0].x, starts),
            Spot::new(bend[0].x, starts + down.min(drawn)),
        ];
        let share = ((drawn - down) / across).max(0.0);
        let mut marks = vec![line(trunk, self.trunk)];
        if share > 0.0 {
            marks.push(line(trimmed(&bend, share), knot.ink));
        }
        marks
    }

    fn marks(&self, within: Bounds<Pixels>) -> Vec<Mark> {
        let spots = self.spots(within);
        let mut ends: HashMap<Place, f32> = HashMap::new();
        for knot in &self.knots {
            let settled = knot.outer.filter(|_| knot.came >= 1.0);
            if let Some((outer, spot)) = settled.zip(spots.get(&knot.place)) {
                let end = ends.entry(outer).or_insert(spot.y);
                *end = end.max(spot.y);
            }
        }
        let mut marks = Vec::new();
        for (outer, end) in &ends {
            if let Some(from) = spots.get(outer) {
                let trunk = vec![
                    Spot::new(from.x, from.y + UNDER_A_SIGN),
                    Spot::new(from.x, end - team::CORNER),
                ];
                marks.push(line(trunk, self.trunk));
            }
        }
        for knot in &self.knots {
            let outer = knot.outer.and_then(|outer| spots.get(&outer));
            if let Some((from, to)) = outer.zip(spots.get(&knot.place)) {
                let bend = vec![
                    Spot::new(from.x, to.y - team::CORNER),
                    Spot::new(from.x, to.y),
                    Spot::new(to.x - HALF_A_SIGN, to.y),
                ];
                if knot.came >= 1.0 {
                    marks.push(line(bend, knot.ink));
                    continue;
                }
                let settled = knot.outer.and_then(|outer| ends.get(&outer));
                let starts = settled.copied().unwrap_or(from.y + UNDER_A_SIGN);
                marks.extend(self.grows(starts, bend, knot));
            }
        }
        for flight in &self.flights {
            if let Some(way) = self.way(flight, &spots) {
                marks.extend(on_the_way(&way, flight.share, self.bright));
            }
        }
        marks
    }
}

pub(super) fn wires(around: &Around<'_>, places: &Places, cx: &App) -> impl IntoElement + use<> {
    let rows = &around.plan.rows;
    let seen: Vec<Place> = around.plan.order();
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
        ink: match row {
            Row::Member { member, .. } => bend_ink(member.standing(), cx),
            _ => came_back(),
        },
        came: match row {
            Row::Member { member, .. } => around.eye.came(member).opened,
            _ => 1.0,
        },
    });
    let flights = around.picture.words.iter().filter_map(|word| {
        let (from, to) = travels(word)?;
        let share = around.eye.share(word.id(), word.at, team::TRAVEL);
        (share < 1.0).then_some(())?;
        Some(Flight {
            from: stands_for(from)?,
            to: stands_for(to)?,
            share,
        })
    });
    let line = f32::from(size::TITLE_LINE) / 2.0;
    let net = Net {
        knots: knots.collect(),
        flights: flights.collect(),
        places: Rc::clone(places),
        middle: match around.plan.is_tight {
            true => line,
            false => line + f32::from(space::S0_5),
        },
        trunk: came_back(),
        bright: cx.theme().foreground,
    };
    sketch(move |bounds| net.marks(bounds))
}
