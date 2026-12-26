pub mod pointing;

pub mod size {
    use gpui_kit::{Pixels, px};

    pub const SIGN: Pixels = px(10.);
    pub const ARROW: (Pixels, Pixels) = (px(13.), px(17.));
    pub const EDGE: Pixels = px(1.5);
    pub const FRAME: Pixels = px(2.);
    pub const HAIR: Pixels = px(1.);
    pub const FAINT: f32 = 0.45;
    pub const FRAME_GAP: Pixels = px(3.);
    pub const PRESS: (Pixels, Pixels) = (px(7.), px(17.));
    pub const TRAIL: Pixels = px(3.);
    pub const HEAD: Pixels = px(7.);
    pub const STEP: Pixels = px(2.5);
    pub const STEPS: [f32; 3] = [0.6, 0.4, 0.2];
    pub const TEXT: Pixels = px(12.);
    pub const LINE: Pixels = px(16.);
    pub const PAD: (Pixels, Pixels) = (px(6.), px(3.));
    pub const AWAY: Pixels = px(6.);
    pub const DIP: f32 = 0.84;
    pub const HOME: (f32, f32) = (0.8, 0.88);
    pub const LABEL_BESIDE: Pixels = px(12.);
    pub const LABEL_BELOW: Pixels = px(14.);
}

pub mod time {
    use std::time::Duration;

    pub const NEAR: Duration = Duration::from_millis(120);
    pub const FAR: Duration = Duration::from_millis(260);
    pub const HURRY: Duration = Duration::from_millis(50);
    pub const DWELL: Duration = Duration::from_millis(30);
    pub const AHEAD: Duration = Duration::from_millis(100);
    pub const QUICK: Duration = Duration::from_millis(900);
    pub const STEPS: Duration = Duration::from_millis(1_200);
    pub const SLIDE: Duration = Duration::from_millis(320);
    pub const PRESS: Duration = Duration::from_millis(340);
    pub const DIP: Duration = Duration::from_millis(150);
    pub const FADE: Duration = Duration::from_millis(160);
    pub const LINGER: Duration = Duration::from_millis(260);
    pub const LETTER: Duration = Duration::from_millis(26);
    pub const SAID: Duration = Duration::from_millis(1_400);
    pub const RESULT: Duration = Duration::from_millis(2_400);
    pub const LEAVES: Duration = Duration::from_secs(6);
    pub const PROOF: Duration = Duration::from_millis(80);
}
