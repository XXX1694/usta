use std::ops::Range;

use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const HEIGHT: Size = at(24.);
pub const EDGE: Pixels = px(12.);
pub const PAD: Pixels = px(8.);
pub const MIDDLE: Pixels = px(24.);
pub const AFTER_A_SIGN: Pixels = px(6.);
pub const BETWEEN_WORDS: Pixels = px(4.);
pub const BETWEEN_RUNS: Pixels = px(8.);
pub const POPOVER: Size = at(320.);
pub const BRANCH: Range<Size> = at(72.)..at(260.);
pub const BRANCH_AT_EASE: Size = at(160.);
