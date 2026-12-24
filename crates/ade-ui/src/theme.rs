use gpui_kit::App;

use crate::look;

pub const UI_FONT: &str = ".SystemUIFont";
#[cfg(target_os = "macos")]
pub const MONO_FONT: &str = ".AppleSystemUIFontMonospaced";
#[cfg(not(target_os = "macos"))]
pub const MONO_FONT: &str = "JetBrains Mono";
pub const TERMINAL_FONT: &str = "JetBrains Mono";

pub fn apply(cx: &mut App, bundled_fonts: bool) {
    look::wear(look::black(), bundled_fonts, cx);
}

pub mod layout {
    use std::ops::Range;

    use gpui_kit::{Pixels, Rems, px, rems};

    pub const TRAFFIC_LIGHTS: Pixels = px(19.);
    #[cfg(target_os = "macos")]
    pub const LIGHTS_ROOM: Pixels = px(86.);
    #[cfg(not(target_os = "macos"))]
    pub const LIGHTS_ROOM: Pixels = px(12.);
    pub const CORNER_ROOM: Pixels = px(180.);
    pub const HEAD_TAKES: Pixels = px(120.);
    pub const WINDOW_WIDTH: Pixels = px(1440.);
    pub const WINDOW_HEIGHT: Pixels = px(900.);
    pub const WINDOW_MIN_WIDTH: Pixels = px(880.);
    pub const WINDOW_MIN_HEIGHT: Pixels = px(640.);
    pub const REACHABLE_WIDTH: Pixels = px(200.);
    pub const REACHABLE_HEIGHT: Pixels = px(52.);
    pub const REFUSAL_WIDTH: Pixels = px(440.);
    pub const REFUSAL_HEIGHT: Pixels = px(240.);
    pub const SIDEBAR_WIDTH: Pixels = px(264.);
    pub const SIDEBAR_WORDED: Pixels = px(248.);
    pub const SIDEBAR_RANGE: Range<Pixels> = px(216.)..px(360.);
    pub const PANEL_WIDTH: Pixels = px(480.);
    pub const PANEL_RANGE: Range<Pixels> = px(320.)..px(760.);
    pub const CENTER_MIN: Pixels = px(440.);
    pub const LIST_OVERDRAW: Pixels = px(640.);
    pub const GALLERY_WIDTH: Rems = rems(64.);
    pub const NOTE_SHARE: f32 = 0.45;
    pub const DETAIL_LINES: usize = 28;
    pub const GOAL_LINES: usize = 2;
    pub const TOAST_LINES: usize = 3;
    pub const DIFF_LINES: usize = 60;
    pub const REVIEW_LINES: usize = 500;
    pub const QA_STEPS: usize = 6;
    pub const TERMINAL_PADDING: Pixels = px(20.);
    pub const TERMINAL_LINE_HEIGHT: f32 = 1.4;
    pub const TERMINAL_CELL_ASPECT: f32 = 0.6;
    pub const WHEEL_BURST: u32 = 12;
    pub const TERMINAL_CURSOR_STROKE: Pixels = px(2.);
    pub const HAIRLINE: Pixels = px(1.);
    pub const DIALOG_WIDTH: Pixels = px(520.);
    pub const ALERT_WIDTH: Pixels = px(420.);
    pub const STAGE_WIDTH: Pixels = px(720.);
    pub const PALETTE_WIDTH: Pixels = px(640.);
    pub const PALETTE_HEIGHT: Pixels = px(420.);
}
