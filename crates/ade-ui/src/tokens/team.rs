use std::time::Duration;

use gpui_kit::{Pixels, px};

pub const TRAVEL: Duration = Duration::from_millis(600);
pub const LIGHTS: Duration = Duration::from_millis(500);
pub const PRUNED: Duration = Duration::from_millis(1_200);
pub const STILL_STEP: Duration = Duration::from_millis(900);
pub const LINE_COMES: Duration = Duration::from_millis(130);
pub const APART: Duration = Duration::from_millis(60);
pub const DIGIT: Duration = Duration::from_millis(200);
pub const BAND: Duration = Duration::from_millis(1_800);
pub const BAND_RUNS: f32 = 0.78;
pub const BAND_LETTERS: f32 = 5.;
pub const RING_TURNS: Duration = Duration::from_millis(960);
pub const PLATE_RESTS: Duration = Duration::from_millis(500);
pub const PLATE_COMES: Duration = Duration::from_millis(120);
pub const PLATE_GOES: Duration = Duration::from_millis(60);

pub const ROOMY: f32 = 32.;
pub const TIGHT: f32 = 28.;
pub const LINE: f32 = 22.;
pub const UNDER: f32 = 6.;
pub const SLOT: Pixels = px(16.);
pub const LANE: f32 = 22.;
pub const WORN_AIR: f32 = 4.;
pub const TIME: Pixels = px(36.);
pub const NAME_SHARE: f32 = 0.6;

pub const WIRE: u32 = 0x2f2f2f;
pub const WIRE_WIDTH: f32 = 1.5;
pub const WIRE_BEND: f32 = 0.35;
pub const WIRE_LIVE: f32 = 0.34;
pub const LIGHT_SHARE: f32 = 0.3;
pub const ROOT: Pixels = px(6.);

pub const RING: Pixels = px(12.);
pub const RING_WORN: Pixels = px(22.);
pub const RING_WIDTH: f32 = 1.5;
pub const RING_ARC: f32 = 0.3;
pub const RING_GAP: f32 = 0.2;
pub const RING_DASHES: usize = 8;
pub const RING_DASHES_WORN: usize = 12;
pub const WORN_ICON: Pixels = px(12.);

pub const AXIS: f32 = 24.;
pub const BAR_PAD: f32 = 8.;
pub const BAR_LEAST: f32 = 3.;
pub const THREAD: f32 = 2.;
pub const THREAD_LEAST: f32 = 14.;
pub const WORKS_SHARE: f32 = 0.18;
pub const WAITS_SHARE: f32 = 0.08;
pub const DONE: u32 = 0x242424;
pub const WAITED: u32 = 0x171717;
pub const FUTURE: u32 = 0x121212;
pub const GRID: u32 = 0x161616;
pub const TICK_ROOM: f32 = 72.;
pub const CLOCK_ROOM: f32 = 44.;
pub const CLOCK: f32 = 64.;
pub const REWIND_WAITS: Duration = Duration::from_millis(130);

pub const PLATE: Pixels = px(300.);
pub const PLATE_LINES: usize = 3;
pub const PLATE_FILES: usize = 3;

pub const WORD: Pixels = px(44.);
pub const NEWEST: Pixels = px(28.);
pub const TALK_LEAST: f32 = 180.;
pub const TALK_WIDE: f32 = 440.;
pub const FROM_SHARE: f32 = 0.6;
pub const STEPS_BACK: f32 = 0.35;

pub const ASKED_LINES: usize = 8;
pub const URGENT_LINES: usize = 4;
pub const TASK_LINES: usize = 6;
pub const FOUND_LINES: usize = 3;
pub const RESULT_LINES: usize = 6;
