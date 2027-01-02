use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, ScrollHandle, Stateful, canvas, div};

use crate::commits::{cut_above, cut_below};
use crate::tokens::{isle, size};

#[derive(Clone, Default)]
pub(super) struct Rooms {
    pub(super) outer: Rc<Cell<Pixels>>,
    pub(super) head: Rc<Cell<Pixels>>,
    pub(super) list: ScrollHandle,
}

pub(super) fn measured(height: &Rc<Cell<Pixels>>) -> impl IntoElement + use<> {
    let height = Rc::clone(height);
    canvas(
        move |bounds, window, cx| {
            if height.replace(bounds.size.height) != bounds.size.height {
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

fn whole_rows(room: Pixels, count: usize) -> Option<Pixels> {
    let row = size::ROW.px();
    let step = row + isle::BETWEEN;
    let all = step * count as f32 - isle::BETWEEN;
    if room <= Pixels::ZERO || all <= room {
        return None;
    }
    let fit = (f32::from(room + isle::BETWEEN) / f32::from(step)).floor();
    Some(step * fit.max(1.) - isle::BETWEEN)
}

impl Rooms {
    pub(super) fn listed(&self, count: usize, rows: Stateful<Div>, cx: &App) -> AnyElement {
        let room = self.outer.get() - self.head.get() - isle::PAD * 2.;
        let tall = whole_rows(room, count).filter(|_| self.outer.get() > Pixels::ZERO);
        let Some(tall) = tall else {
            return rows.into_any_element();
        };
        let passed = -self.list.offset().y;
        let is_cut_below = passed < self.list.max_offset().y - isle::PAD / 2.;
        let is_cut_above = passed > isle::PAD / 2.;
        div()
            .relative()
            .w_full()
            .child(rows.h(tall).overflow_y_scroll().track_scroll(&self.list))
            .when(is_cut_above, |list| list.child(cut_above(cx)))
            .when(is_cut_below, |list| list.child(cut_below(cx)))
            .into_any_element()
    }
}
