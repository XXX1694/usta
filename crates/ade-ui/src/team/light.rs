use gpui_kit::prelude::*;
use gpui_kit::{HighlightStyle, Hsla, SharedString, StyledText};

use crate::pulse::in_time;
use crate::tokens::{mix, team};

fn lit(text: SharedString, base: Hsla, bright: Hsla, at: f32) -> StyledText {
    let band = team::BAND_LETTERS;
    let count = text.chars().count() as f32;
    let middle = at / team::BAND_RUNS * (count + 2.0 * band) - band;
    let shines = text.char_indices().enumerate().filter_map(|(place, it)| {
        let share = 1.0 - (place as f32 - middle).abs() / band;
        let (from, letter) = it;
        (share > 0.0).then(|| {
            let style = HighlightStyle {
                color: Some(mix(base, bright, share)),
                ..HighlightStyle::default()
            };
            (from..from + letter.len_utf8(), style)
        })
    });
    let shines: Vec<_> = shines.collect();
    StyledText::new(text).with_highlights(shines)
}

pub(super) fn running(text: SharedString, base: Hsla, bright: Hsla) -> impl IntoElement {
    in_time(team::BAND, move |at| {
        lit(text, base, bright, at).into_any_element()
    })
}
