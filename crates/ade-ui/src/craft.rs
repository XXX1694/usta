use std::time::Duration;

use gpui_kit::{HighlightStyle, Hsla, SharedString, StyledText};

use crate::tokens::{mix, motion};

pub const VERBS: [&str; 10] = [
    "Forging",
    "Tempering",
    "Chiseling",
    "Planing",
    "Measuring twice",
    "Joining",
    "Sanding",
    "Sharpening",
    "Weaving",
    "Polishing",
];

const BAND: f32 = 3.0;
const MINUTE: u64 = 60;

pub fn verb(elapsed: Duration) -> &'static str {
    let turn = elapsed.as_millis() / motion::VERB.as_millis().max(1);
    let index = usize::try_from(turn).unwrap_or(0) % VERBS.len();
    VERBS[index]
}

pub fn clock(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    if seconds < MINUTE {
        format!("{seconds}s")
    } else {
        format!("{}m {:02}s", seconds / MINUTE, seconds % MINUTE)
    }
}

pub fn shimmer(text: SharedString, base: Hsla, bright: Hsla, at: f32) -> StyledText {
    let count = text.chars().count() as f32;
    let center = at * (count + 2.0 * BAND) - BAND;
    let mut offset = 0;
    let mut highlights = Vec::new();
    for (index, ch) in text.chars().enumerate() {
        let share = 1.0 - ((index as f32) - center).abs() / BAND;
        let len = ch.len_utf8();
        highlights.push((
            offset..offset + len,
            HighlightStyle {
                color: Some(mix(base, bright, share.max(0.0))),
                ..HighlightStyle::default()
            },
        ));
        offset += len;
    }
    StyledText::new(text).with_highlights(highlights)
}
