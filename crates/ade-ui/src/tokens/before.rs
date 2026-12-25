use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const HEM: Pixels = px(2.);
pub const GRIP: Pixels = px(26.);
pub const CHEVRON: (Pixels, Pixels, Pixels) = (px(8.), px(4.5), px(3.5));
pub const WORD_INSET: Pixels = px(10.);
pub const WORD_ROOM: f32 = 0.24;
pub const STEP: f32 = 0.05;
pub const PHONE: (Pixels, Pixels) = (px(190.), px(360.));
pub const PAGE: Pixels = px(340.);
pub const OF_THE_WINDOW: f32 = 0.42;
pub const PHONE_SHARE: f32 = 0.5;
pub const LARGE_WORDS: Size = at(280.);
