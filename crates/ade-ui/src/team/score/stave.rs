use std::rc::Rc;

use ade_core::Standing;
use ade_draw::{Area, Point as Spot};
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Hsla, Pixels};

use super::super::TeamView;
use super::super::around::Around;
use super::super::ground::area_of;
use super::super::paint::{Mark, bar, line, sketch};
use super::super::plan::{Place, Row};
use super::super::scale::Lanes;
use super::super::wires::Places;
use super::bars::{Bar, Inks};
use crate::drawing::trimmed;
use crate::fill;
use crate::glance::Glance;
use crate::tokens::{score, team};

struct Strip {
    place: Place,
    outer: Option<Place>,
    begins: Option<f32>,
    came: f32,
    to_come: Option<Bar>,
    bar: Option<Bar>,
}

struct Stave {
    strips: Vec<Strip>,
    places: Places,
    lanes: Lanes,
    line: f32,
    pointed: Glance,
    quiet: Hsla,
    inks: Inks,
    bright: Hsla,
}

impl Stave {
    fn middle(&self, place: Place, within: Bounds<Pixels>) -> Option<f32> {
        let row = *self.places.borrow().get(&place)?;
        let area: Area = area_of(row, within);
        Some(area.y + area.height / 2.0)
    }

    fn stem(&self, strip: &Strip, within: Bounds<Pixels>) -> Option<Mark> {
        let outer = self
            .strips
            .iter()
            .find(|it| Some(it.place) == strip.outer)?;
        let from = self.middle(outer.place, within)? + score::BAR.points() / 2.0;
        let to = self.middle(strip.place, within)?;
        let x = self.lanes.at(outer.begins?) + score::STEM;
        let ends = self.lanes.at(strip.begins?) - score::STEM_AIR;
        let ends = ends.max(x + score::STEM_LEAST);
        let way = [Spot::new(x, from), Spot::new(x, to), Spot::new(ends, to)];
        let way = match strip.came < 1.0 {
            true => trimmed(&way, strip.came),
            false => way.to_vec(),
        };
        let bend = score::STEM_BEND.min(ends - x);
        Some(line(way, bend, self.inks.wire()))
    }

    fn marks(&self, within: Bounds<Pixels>) -> Vec<Mark> {
        let stems = self.strips.iter();
        let mut marks: Vec<Mark> = stems.filter_map(|strip| self.stem(strip, within)).collect();
        for strip in &self.strips {
            let Some(middle) = self.middle(strip.place, within) else {
                continue;
            };
            if let Some(bar) = &strip.to_come {
                marks.extend(bar.to_come(self.lanes, middle, self.inks));
            }
            if let Some(bar) = &strip.bar {
                marks.extend(bar.marks(self.lanes, middle, strip.came, self.inks));
            }
        }
        let bottom = f32::from(within.size.height);
        let upright = |share: f32, ink: Hsla| {
            let at = self.lanes.at(share) - team::HAIR / 2.0;
            bar(Area::new(at, 0.0, team::HAIR, bottom), 0.0, ink)
        };
        if self.pointed.is_seen() {
            let ink = self.quiet.opacity(self.pointed.shown);
            marks.push(upright(self.pointed.at, ink));
        }
        marks.push(upright(self.line, self.bright));
        marks
    }
}

impl TeamView {
    pub(super) fn stave(&self, around: &Around<'_>, cx: &App) -> impl IntoElement + use<> {
        let is_a_film = around.eye.is_a_film();
        let (scale, at) = (around.scale, around.eye.at);
        let strips = around.plan.rows.iter().map(|row| {
            let place = row.place();
            let whole = match row {
                Row::Member { member, .. } => Some(Bar::of(member, scale, around.whole.at)),
                Row::Done { under, .. } => {
                    let done = around.whole.launched_by(*under);
                    let done = done.filter(|member| member.standing() == Standing::Done);
                    Some(Bar::of_many(done, scale, around.whole.at))
                }
                Row::More { .. } => None,
            };
            let (outer, bar, came) = match row {
                Row::Member { member, .. } => {
                    let now = around.picture.who(member.key());
                    let outer = Place::Member(member.launched_by());
                    (
                        (!member.is_main() && now.is_some()).then_some(outer),
                        now.map(|now| Bar::of(now, scale, at)),
                        now.map_or(1.0, |now| around.eye.came(now).line),
                    )
                }
                Row::Done { under, .. } => {
                    let begun = around.picture.launched_by(*under);
                    let begun = begun.filter(|now| {
                        let then = around.whole.who(now.key());
                        then.is_some_and(|then| then.standing() == Standing::Done)
                    });
                    let begun = Bar::of_many(begun, scale, at);
                    (Some(Place::Member(*under)), Some(begun), 1.0)
                }
                Row::More { .. } => (None, None, 1.0),
            };
            Strip {
                place,
                outer,
                begins: whole.as_ref().and_then(Bar::begins),
                came,
                to_come: whole.filter(|_| is_a_film),
                bar,
            }
        });
        let stave = Stave {
            strips: strips.collect(),
            places: Rc::clone(&self.places),
            lanes: around.lanes,
            line: around.line,
            pointed: around.pointed.0,
            quiet: fill::idle(cx),
            inks: Inks::of(cx),
            bright: cx.theme().foreground,
        };
        sketch(move |within| stave.marks(within))
    }
}
