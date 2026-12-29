use std::ops::Range;
use std::time::Duration;

use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const ROW: Size = at(28.);
pub const NAMES: Size = at(18.);
pub const FEW: u16 = 5;
pub const APART_LANES: Pixels = px(10.);
pub const PITCH: Range<Pixels> = px(8.)..px(10.);
pub const SHARE: f32 = 0.25;
pub const REACH: f32 = 0.38;
pub const ROOMY: Pixels = px(230.);
pub const LEAD: Pixels = px(20.);
pub const APART: Pixels = px(8.);
pub const LABEL: Size = at(36.);
pub const LINE: Pixels = px(1.5);
pub const BAND: Pixels = px(3.);
pub const BEND: Pixels = px(6.);
pub const DASHES: [Pixels; 2] = [px(4.), px(3.)];
pub const TURN: f32 = 1.57;
pub const GAP: Pixels = px(2.);
pub const DOT: Pixels = px(7.);
pub const MERGE: Pixels = px(5.);
pub const HERE: Pixels = px(13.);
pub const SIGN: Size = at(20.);
pub const BRANCH: f32 = 0.6;
pub const LINK: f32 = 0.42;
pub const HALF: f32 = 0.5;
pub const CUT: Pixels = px(8.);
pub const FADE: Pixels = px(24.);
pub const JOINS: Duration = Duration::from_millis(340);
pub const MEETS: Duration = Duration::from_millis(260);
pub const MEETS_IN: Duration = Duration::from_millis(80);
