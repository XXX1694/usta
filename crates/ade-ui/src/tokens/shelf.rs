use std::time::Duration;

use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const TILE: Pixels = px(56.);
pub const SMALL: Pixels = px(40.);
pub const PICTURE: Pixels = px(132.);
pub const WIDEST: Pixels = px(320.);
pub const NARROWEST: Pixels = px(72.);
pub const NAME: Size = at(168.);
pub const ROWS: f32 = 2.6;
pub const NAMED_IN_A_ROW: f32 = 0.5;
pub const LANDING: Size = at(252.);
pub const CLOSE_REACH: Pixels = px(24.);
pub const CLOSE: Pixels = px(18.);
pub const CLOSE_SIGN: Pixels = px(12.);
pub const LARGE_EDGE: Pixels = px(28.);
pub const LETTERS: usize = 24;
pub const ENDING: usize = 9;
pub const LATE: Duration = Duration::from_secs(4);
pub const PATIENCE: Duration = Duration::from_secs(14);
pub const THUMB: u32 = 640;
pub const WHOLE: u32 = 3_200;
