use std::ops::Range;
use std::time::Duration;

use ade_words::{self as say, figures};
use gpui_kit::{HighlightStyle, Hsla, SharedString, StyledText};

use crate::tokens::{mix, motion};

pub const VERBS: [fn() -> &'static str; 9] = [
    say::status::forging,
    say::status::tempering,
    say::status::chiseling,
    say::status::measuring,
    say::status::joining,
    say::status::sanding,
    say::status::sharpening,
    say::status::weaving,
    say::status::polishing,
];

const BAND: f32 = 3.0;

pub fn verb(elapsed: Duration) -> &'static str {
    let turn = elapsed.as_millis() / motion::VERB.as_millis().max(1);
    let index = usize::try_from(turn).unwrap_or(0) % VERBS.len();
    VERBS[index]()
}

pub fn clock(elapsed: Duration) -> String {
    figures::clock(elapsed.as_secs())
}

pub fn shimmer(text: SharedString, base: Hsla, bright: Hsla, at: f32) -> StyledText {
    let whole = 0..text.len();
    shimmer_of(text, &whole, (base, bright), at)
}

pub fn shimmer_of(
    text: SharedString,
    shown: &Range<usize>,
    (base, bright): (Hsla, Hsla),
    at: f32,
) -> StyledText {
    let count = text.chars().count() as f32;
    let center = at * (count + 2.0 * BAND) - BAND;
    let mut offset = 0;
    let mut highlights = Vec::new();
    for (index, ch) in text.chars().enumerate() {
        let share = 1.0 - ((index as f32) - center).abs() / BAND;
        let len = ch.len_utf8();
        let lit = mix(base, bright, share.max(0.0));
        let seen = match shown.contains(&offset) {
            true => HighlightStyle {
                color: Some(lit),
                ..HighlightStyle::default()
            },
            false => HighlightStyle {
                fade_out: Some(1.0),
                ..HighlightStyle::default()
            },
        };
        highlights.push((offset..offset + len, seen));
        offset += len;
    }
    StyledText::new(text).with_highlights(highlights)
}
