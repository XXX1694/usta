use std::time::Duration;

use gpui_kit::{Pixels, px};

pub const TRAVEL: Duration = Duration::from_millis(600);
pub const ARRIVES: Duration = Duration::from_millis(240);
pub const FOLDS: Duration = Duration::from_millis(240);
pub const LIGHTS: Duration = Duration::from_millis(500);
pub const PRUNED: Duration = Duration::from_millis(1_200);
pub const STILL_STEP: Duration = Duration::from_millis(900);

pub const SIGN: Pixels = px(10.);
pub const SLOT: Pixels = px(16.);
pub const LANE: f32 = 20.;
pub const TIME: Pixels = px(36.);
pub const CORNER: f32 = 7.;
pub const DOT: f32 = 3.;

pub const MOST_ROOMY: usize = 8;
pub const OPEN: f32 = 44.;
pub const FOLDED: f32 = 34.;
pub const TIGHT: f32 = 28.;
pub const BAR: f32 = 6.;
pub const BAR_TIGHT: f32 = 4.;
pub const UNDER_BAR: f32 = 10.;
pub const UNDER_BAR_FOLDED: f32 = 5.;
pub const UNDER_BAR_TIGHT: f32 = 3.;
pub const SAID: f32 = 4.;
pub const SAID_LIT: f32 = 8.;
pub const REACH: Pixels = px(14.);
pub const WAITS_SHARE: f32 = 0.33;
pub const SHIMMERS: f32 = 0.55;
pub const FROM_SHARE: f32 = 0.6;

pub const WORD: Pixels = px(44.);
pub const NEWEST: Pixels = px(28.);
pub const LAST: f32 = 60.;
pub const TALK_LEAST: f32 = 180.;
pub const PLAYHEAD: Pixels = px(18.);
pub const STEPS_BACK: f32 = 0.35;

pub const ASKED_LINES: usize = 8;
pub const URGENT_LINES: usize = 4;
pub const TASK_LINES: usize = 6;
pub const FOUND_LINES: usize = 3;
