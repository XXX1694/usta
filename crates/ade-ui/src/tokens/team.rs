use std::time::Duration;

use gpui_kit::{Pixels, px};

pub const TRAVEL: Duration = Duration::from_millis(620);
pub const ARRIVES: Duration = Duration::from_millis(300);
pub const PRUNED: Duration = Duration::from_millis(1_200);
pub const STILL_STEP: Duration = Duration::from_millis(900);

pub const SIGN: Pixels = px(10.);
pub const SLOT: Pixels = px(16.);
pub const LANE: f32 = 24.;
pub const ROW: Pixels = px(48.);
pub const COMPACT: Pixels = px(28.);
pub const CROWD: usize = 7;
pub const LOW: Pixels = px(720.);
pub const WORD: Pixels = px(44.);
pub const TIME: Pixels = px(36.);
pub const CORNER: f32 = 7.;
pub const DOT: f32 = 3.5;
pub const TREE_SHARE: f32 = 0.56;
pub const SCORE_SHARE: f32 = 0.68;

pub const LANE_ROW: Pixels = px(62.);
pub const LANE_COMPACT: Pixels = px(37.);
pub const AXIS: Pixels = px(22.);
pub const BAR: f32 = 6.;
pub const UNDER_BAR: f32 = 5.;

pub const THREAD: f32 = 16.;
pub const THREADS_ROOM: f32 = 96.;
pub const THREAD_BEND: f32 = 14.;

pub const ASKED_LINES: usize = 8;
pub const TASK_LINES: usize = 6;
pub const TRACK: Pixels = px(28.);
