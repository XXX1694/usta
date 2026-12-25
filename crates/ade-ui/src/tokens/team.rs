use std::time::Duration;

use gpui_kit::{Pixels, px};

use super::scale::{Size, at};

pub const TRAVEL: Duration = Duration::from_millis(600);
pub const LIGHTS: Duration = Duration::from_millis(500);
pub const PRUNED: Duration = Duration::from_millis(1_200);
pub const STILL_STEP: Duration = Duration::from_millis(900);
pub const LINE_COMES: Duration = Duration::from_millis(130);
pub const APART: Duration = Duration::from_millis(60);
pub const RING_TURNS: Duration = Duration::from_millis(960);
pub const PLATE_RESTS: Duration = Duration::from_millis(500);
pub const PLATE_COMES: Duration = Duration::from_millis(120);
pub const PLATE_GOES: Duration = Duration::from_millis(60);

pub const ROW: Size = at(28.);
pub const BAR: Size = at(24.);
pub const BAR_CORNER: f32 = 4.;
pub const LINE: Size = at(22.);
pub const UNDER: Size = at(6.);
pub const SLOT: Size = at(16.);
pub const LANE: Size = at(22.);
pub const TIME: Size = at(36.);
pub const NAME_SHARE: f32 = 0.6;

pub const WIRE_WIDTH: f32 = 1.5;
pub const WIRE_BEND: f32 = 0.35;
pub const LIGHT_SHARE: f32 = 0.3;
pub const ROOT: Pixels = px(6.);

pub const RING: Pixels = px(12.);
pub const RING_WIDTH: f32 = 1.5;
pub const RING_ARC: f32 = 0.3;
pub const RING_DASHES: usize = 8;

pub const AXIS: Size = at(24.);
pub const BAR_PAD: Size = at(8.);
pub const BAR_LEAST: f32 = 3.;
pub const TICK: f32 = 2.;
pub const BY_THE_DOT: f32 = 6.;
pub const TICK_ROOM: Size = at(72.);
pub const CLOCK_ROOM: Size = at(44.);
pub const CLOCK: Size = at(64.);
pub const REWIND_WAITS: Duration = Duration::from_millis(130);

pub const PLATE: Size = at(300.);
pub const PLATE_ROOM: Size = at(200.);
pub const PLATE_LINES: usize = 3;
pub const PLATE_FILES: usize = 3;

pub const WORD: Size = at(44.);
pub const NEWEST: Size = at(28.);
pub const TALK_LEAST: Size = at(180.);
pub const TALK_WIDE: Size = at(440.);
pub const FROM_SHARE: f32 = 0.6;
pub const STEPS_BACK: f32 = 0.35;

pub const ASKED_LINES: usize = 8;
pub const URGENT_LINES: usize = 4;
pub const TASK_LINES: usize = 6;
pub const FOUND_LINES: usize = 3;
pub const RESULT_LINES: usize = 6;

pub const HAIR: f32 = 1.;
pub const AIR: f32 = 6.;
pub const FADES: f32 = 8.;
pub const WIRE_AIR: f32 = 3.;
pub const TICK_CORNER: f32 = 1.;
pub const GLYPH: Size = at(7.4);
pub const AROUND_CONTROLS: Size = at(104.);
pub const CONTROLS_AIR: f32 = 84.;
pub const GUESSED_WIDTH: Size = at(416.);
pub const ABOVE_THE_LIST: Size = at(110.);
