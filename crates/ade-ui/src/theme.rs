use gpui_kit::App;

use crate::look;
use crate::prefs;

pub const UI_FONT: &str = ".SystemUIFont";
#[cfg(target_os = "macos")]
pub const MONO_FONT: &str = ".AppleSystemUIFontMonospaced";
#[cfg(not(target_os = "macos"))]
pub const MONO_FONT: &str = "JetBrains Mono";
pub const TERMINAL_FONT: &str = "JetBrains Mono";

pub fn apply(cx: &mut App, bundled_fonts: bool) {
    let choice = prefs::read(cx).look.clone();
    look::wear(look::usual(), bundled_fonts, cx);
    look::follow(&choice, cx);
}

pub mod layout {
    use std::ops::Range;

    use gpui_kit::{Pixels, Rems, px, rems};

    use crate::tokens::scale::{Size, at};

    pub const TRAFFIC_LIGHTS: Pixels = px(19.);
    #[cfg(target_os = "macos")]
    pub const LIGHTS_ROOM: Pixels = px(86.);
    #[cfg(not(target_os = "macos"))]
    pub const LIGHTS_ROOM: Pixels = px(12.);
    pub const CORNER_ROOM: Size = at(180.);
    pub const HEAD_TAKES: Size = at(120.);
    pub const WINDOW_WIDTH: Pixels = px(1440.);
    pub const WINDOW_HEIGHT: Pixels = px(900.);
    pub const WINDOW_MIN_WIDTH: Pixels = px(880.);
    pub const WINDOW_MIN_HEIGHT: Pixels = px(684.);
    pub const PANEL_WINDOW_WIDTH: Pixels = px(720.);
    pub const PANEL_WINDOW_HEIGHT: Pixels = px(800.);
    pub const PANEL_WINDOW_LEAST: Pixels = px(480.);
    pub const REACHABLE_WIDTH: Pixels = px(200.);
    pub const REACHABLE_HEIGHT: Pixels = px(52.);
    pub const REFUSAL_WIDTH: Pixels = px(440.);
    pub const REFUSAL_HEIGHT: Pixels = px(240.);
    pub const PANEL_WIDTH: Pixels = px(480.);
    pub const PANEL_RANGE: Range<Pixels> = px(320.)..px(760.);
    const PANEL_WORDS: Size = at(284.);
    pub const CENTER_MIN: Size = at(440.);
    pub const LIST_OVERDRAW: Pixels = px(640.);
    pub const LIST_IS_IN_PLACE: Pixels = px(0.5);
    pub const WHEEL_LINE: Pixels = px(20.);
    pub const GALLERY_WIDTH: Rems = rems(64.);
    pub const NOTE_SHARE: f32 = 0.45;
    pub const DETAIL_LINES: usize = 28;
    pub const WHOLE_LINES: usize = 2_000;
    pub const GOAL_LINES: usize = 2;
    pub const SIDE_QUESTION_LINES: usize = 3;
    pub const TOAST_LINES: usize = 3;
    pub const PR_TITLE_LINES: usize = 3;
    pub const COMMENT_LINES: usize = 6;
    pub const ISSUE_LINES: usize = 6;
    pub const ISSUE_LETTERS: usize = 70;
    pub const ISSUE_ROOM: Pixels = px(240.);
    pub const PR_LEAST_LINES: usize = 6;
    pub const PR_MOST_LINES: usize = 24;
    pub const DIFF_LINES: usize = 60;
    pub const REVIEW_LINES: usize = 500;
    pub const QA_STEPS: usize = 6;
    pub const QA_STEPS_LOW: usize = 3;
    pub const TERMINAL_PADDING: Pixels = px(20.);
    pub const TERMINAL_LINE_HEIGHT: f32 = 1.4;
    pub const TERMINAL_CELL_ASPECT: f32 = 0.6;
    pub const WHEEL_BURST: u32 = 12;
    pub const TERMINAL_CURSOR_STROKE: Pixels = px(2.);
    pub const HAIRLINE: Pixels = px(1.);
    pub const TWO_CODE_AREAS: Pixels = px(881.);
    pub const THREE_PARTS: Pixels = px(640.);
    pub const DIALOG_WIDTH: Size = at(520.);
    pub const ALERT_WIDTH: Size = at(420.);
    pub const DECISION_WIDTH: Size = at(520.);
    pub const STAGE_WIDTH: Size = at(720.);
    pub const BACK_WIDTH: Size = at(560.);
    pub const EDITS_WIDTH: Size = at(760.);
    pub const EDITS_HEIGHT: Size = at(520.);
    pub const BACK_LIST_HEIGHT: Size = at(400.);
    pub const BROKE_AROUND_THE_LIST: Size = at(260.);
    pub const BACK_AIR: Pixels = px(140.);
    pub const BACK_WORDS: Size = at(120.);
    pub const BACK_STAYS_HEIGHT: Size = at(96.);
    pub const PALETTE_WIDTH: Size = at(640.);
    pub const PALETTE_HEIGHT: Size = at(420.);

    pub fn panel_range() -> Range<Pixels> {
        PANEL_RANGE.start.max(PANEL_WORDS.px())..PANEL_RANGE.end
    }
}

#[cfg(test)]
mod least_window {
    use gpui_kit::px;

    use super::layout;
    use crate::tokens::scale::set_scale;
    use crate::tokens::size;

    #[test]
    fn the_least_window_gives_the_strip_its_room() {
        assert_eq!(layout::WINDOW_MIN_WIDTH, px(880.));
        assert_eq!(layout::WINDOW_MIN_HEIGHT, px(684.));
        assert_eq!(size::HEAD, px(52.));
        assert_eq!(
            size::island_head(),
            size::HEAD,
            "the strip and the heads under it are one height"
        );
        set_scale(1.3);
        let words = size::NAME_LINE + size::CAPTION_LINE;
        let air = size::island_head() - words;
        set_scale(1.0);
        assert!(
            air >= size::ISLAND_AIR - layout::HAIRLINE,
            "the head grows with its two lines"
        );
        assert_eq!(
            layout::WINDOW_MIN_HEIGHT,
            px(640.) + (size::HEAD - px(8.)),
            "the strip costs forty-four over the old edge of eight"
        );
    }
}
