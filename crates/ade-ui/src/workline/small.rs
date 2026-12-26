use gpui_kit::prelude::*;
use gpui_kit::{Div, canvas, div, point};

use super::drawn::Drawn;
use super::lay::Lay;
use super::paint::{Lit, Moves, paint};

pub(crate) fn at_home(drawn: Drawn) -> Div {
    let painted = canvas(
        |bounds, _, _| point(bounds.left(), bounds.center().y),
        move |bounds, corner, window, cx| {
            let count = drawn.marks.len();
            let lay = Lay::at_home(bounds.size.width, count);
            let moves = Moves::at_rest(lay, count);
            paint(&drawn, &moves, Lit::default(), corner, window, cx);
        },
    );
    div().size_full().child(painted.size_full())
}
