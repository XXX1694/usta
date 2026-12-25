use std::ops::Range;
use std::time::Instant;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{EditorState, RopeExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, ContentMask, Entity, Pixels, Window, canvas, fill};

use super::document::Lit;
use crate::motion::now;
use crate::tokens::motion;

const SHARE: f32 = 0.10;

fn left_of(since: Instant, at: Instant) -> f32 {
    let stood = at.saturating_duration_since(since).as_secs_f32();
    (1. - stood / motion::FOUND.as_secs_f32()).max(0.)
}

pub(super) fn rows_of(field: &EditorState, place: &Range<usize>) -> Range<usize> {
    let text = field.text();
    let first = text.offset_to_point(place.start).row;
    let last = text.offset_to_point(place.end);
    let ends_before = last.column == 0 && last.row > first;
    first..last.row + usize::from(!ends_before)
}

pub(super) fn bounds_of(field: &EditorState, rows: Range<usize>) -> Option<Bounds<Pixels>> {
    let seen = rows.filter_map(|row| field.row_bounds(row));
    seen.reduce(|one, other| one.union(&other))
}

pub(super) fn glow(field: &Entity<EditorState>, lit: Option<&Lit>) -> impl IntoElement + use<> {
    let field = field.clone();
    let lit = lit.map(|lit| (lit.places.clone(), lit.since));
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, cx: &mut App| {
            let Some((places, since)) = lit else {
                return;
            };
            let left = match cx.reduce_motion() {
                true => 1.,
                false => {
                    window.request_animation_frame();
                    left_of(since, now(cx))
                }
            };
            let ink = cx.theme().primary.opacity(SHARE * left);
            let field = field.read(cx);
            let lit = places.iter().filter_map(|place| {
                let rows = rows_of(field, place);
                bounds_of(field, rows)
            });
            let lit: Vec<Bounds<Pixels>> = lit.collect();
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                for place in lit {
                    window.paint_quad(fill(place, ink));
                }
            });
        },
    )
    .absolute()
    .size_full()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_place_goes_out_in_the_time_of_a_find() {
        let since = Instant::now();
        let after = |share: f32| since + motion::FOUND.mul_f32(share);
        assert!((left_of(since, since) - 1.).abs() < 0.01);
        assert!((left_of(since, after(0.5)) - 0.5).abs() < 0.01);
        assert!(left_of(since, after(1.) + Duration::from_secs(1)).abs() < 0.01);
    }
}
