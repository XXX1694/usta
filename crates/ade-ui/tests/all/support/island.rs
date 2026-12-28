pub const EDGE: f32 = 8.;
pub const GAP: f32 = 8.;
pub const GAP_TIGHT: f32 = 4.;

pub fn gap(window: f32) -> f32 {
    if window < 1000. { GAP_TIGHT } else { GAP }
}

pub fn at_the_side(window: f32) -> f32 {
    EDGE + gap(window) / 2.
}

pub fn alone() -> f32 {
    EDGE * 2.
}
