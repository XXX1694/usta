use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const ROW: Size = at(36.).breathes(32., 40.);
pub const ROW_NARROW: Size = at(28.).breathes(26., 32.);
pub const SAID: Size = at(212.);
pub const SAID_SHORTLY: Size = at(104.);
pub const SCALE_NARROW: Size = at(188.);
pub const OVER_THE_NIGHT: Pixels = px(36.);
pub const UNDER_THE_HOURS: Pixels = px(10.);
pub const STRETCH: Pixels = px(8.);
pub const STRETCH_LEAST: Pixels = px(4.);
pub const CORNER: Pixels = px(2.);
pub const FELL: Pixels = px(14.);
pub const LEAST_MINUTES: i64 = 10;
pub const STILL_NOW: i64 = 60;
pub const ROWS_AT_ONCE: usize = 12;
pub const LEAST_TO_FOLD: usize = 2;
