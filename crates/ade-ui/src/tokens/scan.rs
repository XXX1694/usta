use gpui_kit::{Hsla, Pixels, black, px, white};

pub const MODULE: Pixels = px(3.);
pub const QUIET: usize = 4;

pub fn ink() -> Hsla {
    black()
}

pub fn plate() -> Hsla {
    white()
}
