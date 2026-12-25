use ade_draw::Area;
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Context, Hsla, Pixels, Point, Window};

use super::TeamView;
use super::around::Around;
use super::paint::{Mark, bar, sketch};
use super::plan::{Place, Row};
use super::wires::Places;
use crate::fill;
use crate::tokens::radius;

struct Strip {
    place: Place,
    is_over: bool,
    lit: f32,
}

struct Ground {
    strips: Vec<Strip>,
    places: Places,
    pointer: Point<Pixels>,
    lit: Hsla,
}

pub(super) fn area_of(row: Bounds<Pixels>, within: Bounds<Pixels>) -> Area {
    Area::new(
        f32::from(row.left() - within.left()),
        f32::from(row.top() - within.top()),
        f32::from(row.size.width),
        f32::from(row.size.height),
    )
}

impl Ground {
    fn marks(&self, within: Bounds<Pixels>) -> Vec<Mark> {
        let places = self.places.borrow();
        let lit = self.strips.iter().filter_map(|strip| {
            let row = *places.get(&strip.place)?;
            let share = match strip.is_over && row.contains(&self.pointer) {
                true => 1.0,
                false => strip.lit,
            };
            let area = area_of(row, within);
            (share > 0.0).then(|| bar(area, f32::from(radius::MD), self.lit.opacity(share)))
        });
        lit.collect()
    }
}

impl TeamView {
    pub(super) fn ground(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let strips = around.plan.rows.iter().map(|row| Strip {
            place: row.place(),
            is_over: self.plate.is_over(row.place()),
            lit: match row {
                Row::Member { member, .. } => self.lit_for(member.key(), around),
                _ => 0.0,
            },
        });
        let ground = Ground {
            strips: strips.collect(),
            places: std::rc::Rc::clone(&self.places),
            pointer: window.mouse_position(),
            lit: fill::hover(cx),
        };
        sketch(move |within| ground.marks(within))
    }
}
