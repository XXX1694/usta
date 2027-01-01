use std::ops::Range;
use std::time::Duration;

use gpui_kit::{Pixels, px};

pub const ROOMS: Range<f32> = 320.0..600.0;
pub const ROOM_STEP: f32 = 20.;
pub const MORE: f32 = 20.;
pub const APART: Pixels = px(20.);
pub const CAPTION: Pixels = px(12.);
pub const NEAR_LINE: f32 = 6.;
pub const NODES: Duration = Duration::from_millis(300);
pub const LINES: Duration = Duration::from_millis(340);
pub const LINES_AFTER: Duration = Duration::from_millis(200);
pub const PATIENCE: Duration = Duration::from_secs(4);
pub const ZOOM: Range<f32> = 0.25..6.;
pub const LARGE_EDGE: Pixels = px(24.);
pub const LARGE_ROOM: Pixels = px(56.);
pub const GUESSED_ROW: f32 = 74.;
pub const GUESSED_MESSAGE: f32 = 34.;
pub const GUESSED_MOMENT: f32 = 56.;
pub const GUESSED_CHART: f32 = 260.;
