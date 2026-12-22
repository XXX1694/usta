use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{Div, Hsla, div};

use crate::tokens::tally;

pub(crate) fn fits(steps: usize) -> bool {
    steps <= tally::MOST
}

pub(crate) fn tally(steps: usize, ink: Hsla, last: Hsla) -> Div {
    h_flex()
        .flex_none()
        .items_center()
        .gap(tally::GAP)
        .children((0..steps).map(|at| {
            div()
                .w(tally::STROKE)
                .h(tally::TALL)
                .bg(if at + 1 == steps { last } else { ink })
                .when(at > 0 && at % tally::FIVE == 0, |stroke| {
                    stroke.ml(tally::GAP)
                })
        }))
}
