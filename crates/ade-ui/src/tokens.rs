use gpui_kit::{BoxShadow, Hsla, Pixels, Rgba, Styled, point, px};

pub mod space {
    use gpui_kit::{Pixels, px};

    pub const S0_5: Pixels = px(2.);
    pub const S1: Pixels = px(4.);
    pub const S2: Pixels = px(8.);
    pub const S3: Pixels = px(12.);
    pub const S4: Pixels = px(16.);
    pub const S5: Pixels = px(20.);
    pub const S6: Pixels = px(24.);
    pub const S8: Pixels = px(32.);
    pub const S10: Pixels = px(40.);
    pub const S12: Pixels = px(48.);
    pub const ICON_EDGE: Pixels = px(6.);
    pub const CARD: Pixels = S4;
    pub const CARD_GAP: Pixels = S2;
    pub const HANG: Pixels = S6;
    pub const GUTTER: Pixels = S8;
}

pub mod size {
    use gpui_kit::{Pixels, px};

    pub const ICON: Pixels = px(16.);
    pub const ICON_SM: Pixels = px(14.);
    pub const DOT: Pixels = px(8.);
    pub const NODE: Pixels = px(10.);
    pub const ROW_SM: Pixels = px(28.);
    pub const ROW: Pixels = px(32.);
    pub const ROW_LG: Pixels = px(36.);
    pub const ROW_XL: Pixels = px(40.);
    pub const SUBBAR: Pixels = px(44.);
    pub const HEAD: Pixels = px(52.);
    pub const ROW_TWO: Pixels = px(48.);
    pub const ROW_INBOX: Pixels = px(64.);
    pub const KEY: Pixels = px(20.);
    pub const DIGIT: Pixels = px(8.);
    pub const STRIPE: Pixels = px(2.);
    pub const SIGN: Pixels = px(16.);
    pub const CODE_LINE: Pixels = px(20.);
    pub const META_LINE: Pixels = px(18.);
    pub const TITLE_LINE: Pixels = px(22.);
    pub const PROSE_LINE: Pixels = px(24.);
    pub const ASKED: Pixels = px(320.);
    pub const PLAN: Pixels = px(400.);
    pub const LOGO: Pixels = px(28.);
    pub const TILE_SM: Pixels = px(24.);
    pub const TILE: Pixels = px(40.);
    pub const THUMB: Pixels = px(16.);
    pub const TRACK: Pixels = px(4.);
    pub const NOTCH: Pixels = px(3.);
    pub const NOTCH_LOW: Pixels = px(4.);
    pub const NOTCH_RISE: Pixels = px(2.);
}

pub mod device {
    use std::time::Duration;

    use gpui_kit::{Pixels, px};

    pub const OUTLINE: Pixels = px(1.);
    pub const KEYBOARD: Pixels = px(2.);
    pub const MARK: Pixels = px(2.);
    pub const MARGIN: Pixels = px(4.);
    pub const FINGER: Pixels = px(22.);
    pub const FINGER_EDGE: Pixels = px(1.);
    pub const STILL_AFTER: Duration = Duration::from_millis(1_000);
    pub const COVER: f32 = 0.3;
    pub const ISLAND: (f32, f32, f32) = (0.311, 0.092, 0.035);
    pub const NOTCH: (f32, f32, f32) = (0.42, 0.082, 0.051);
    pub const HOLE: (f32, f32) = (0.073, 0.079);
    pub const HOME: f32 = 0.176;
}

pub mod radius {
    use gpui_kit::{Pixels, px};

    pub const SM: Pixels = px(4.);
    pub const MD: Pixels = px(6.);
    pub const LG: Pixels = px(8.);
    pub const XL: Pixels = px(12.);
}

pub trait Type: Styled + Sized {
    fn type_caption(self) -> Self {
        self.text_size(px(12.)).line_height(px(16.))
    }

    fn type_meta(self) -> Self {
        self.text_size(px(13.)).line_height(px(18.))
    }

    fn type_body(self) -> Self {
        self.text_size(px(14.)).line_height(px(22.))
    }

    fn type_prose(self) -> Self {
        self.text_size(px(15.)).line_height(px(24.))
    }

    fn type_title(self) -> Self {
        self.text_size(px(16.)).line_height(px(24.))
    }

    fn type_heading(self) -> Self {
        self.text_size(px(22.)).line_height(px(28.))
    }

    fn type_code(self) -> Self {
        self.text_size(px(13.)).line_height(px(20.))
    }
}

impl<T: Styled> Type for T {}

pub mod motion {
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(120);
    pub const BASE: Duration = Duration::from_millis(180);
    pub const STEP: Duration = Duration::from_millis(40);
    pub const EMBERS: Duration = Duration::from_millis(2_400);
    pub const SHIMMER: Duration = Duration::from_millis(2_400);
    pub const VERB: Duration = Duration::from_millis(3_200);
    pub const SLIDE: f32 = 6.;
    pub const FRESH: Duration = Duration::from_millis(600);
    pub const CALM: Duration = Duration::from_millis(120);
    pub const SECOND: Duration = Duration::from_secs(1);
    pub const AGES: Duration = Duration::from_secs(20);
}

pub fn mix(from: Hsla, to: Hsla, share: f32) -> Hsla {
    let (from, to): (Rgba, Rgba) = (from.into(), to.into());
    let share = share.clamp(0.0, 1.0);
    let lerp = |a: f32, b: f32| a + (b - a) * share;
    Rgba {
        r: lerp(from.r, to.r),
        g: lerp(from.g, to.g),
        b: lerp(from.b, to.b),
        a: lerp(from.a, to.a),
    }
    .into()
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

const GLOW_ALPHA: f32 = 0.32;
pub const RING_ALPHA: f32 = 0.55;
pub const DIM_ALPHA: f32 = 0.4;
pub const IDLE_MIX: f32 = 0.8;
pub const TRACK_MIX: f32 = 0.3;
pub const BUBBLE_MIX: f32 = 0.5;
pub const FINGER_ALPHA: f32 = 0.6;
pub const FINGER_EDGE_ALPHA: f32 = 0.3;
const GLOW_BLUR: Pixels = px(14.);
const HALO_BLUR: Pixels = px(8.);
const RING: Pixels = px(1.);

fn shadow(color: Hsla, blur: Pixels, spread: Pixels) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: blur,
        spread_radius: spread,
        inset: false,
    }
}

pub fn glow(color: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(color.opacity(RING_ALPHA), px(0.), RING),
        shadow(color.opacity(GLOW_ALPHA), GLOW_BLUR, px(0.)),
    ]
}

pub fn inner_ring(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        inset: true,
        ..shadow(color, px(0.), RING)
    }]
}

pub fn halo(color: Hsla, strength: f32) -> Vec<BoxShadow> {
    vec![shadow(
        color.opacity(GLOW_ALPHA * strength),
        HALO_BLUR,
        px(0.),
    )]
}

pub mod width {
    use gpui_kit::{Pixels, px};

    pub const TAG: Pixels = px(40.);
    pub const FIGURE: Pixels = px(52.);
    pub const STEPS: Pixels = px(60.);
    pub const LABEL: Pixels = px(96.);
    pub const FIELD: Pixels = px(160.);
    pub const NAME: Pixels = px(184.);
    pub const METER: Pixels = px(64.);
    pub const LANE_STEPS: Pixels = px(132.);
    pub const LANE_COUNT: Pixels = px(64.);
    pub const LANE_DIFF: Pixels = px(96.);
    pub const LANE_ACTION: Pixels = px(72.);
    pub const LANE_STATE: Pixels = px(116.);
    pub const CHOICE: Pixels = px(128.);
    pub const NOTE: Pixels = px(312.);
    pub const LANE: Pixels = px(370.);
    pub const SAMPLE: Pixels = px(480.);
    pub const CARD_SAMPLE: Pixels = px(760.);
    pub const POPOVER: Pixels = px(288.);
    pub const TOAST: Pixels = px(360.);
    pub const COMPACT: Pixels = px(80.);
    pub const LETTER: Pixels = px(7.);
    pub const COMPOSER_ROOMY: Pixels = px(600.);
    pub const COMPOSER_TIGHT: Pixels = px(460.);
}

pub mod field {
    use std::time::Duration;

    use gpui_kit::{Pixels, px};

    pub const FONT: Pixels = px(13.);
    pub const LINE: Pixels = px(20.);
    pub const MARGIN: Pixels = px(12.);
    pub const GAP: Pixels = px(60.);
    pub const RADIUS: Pixels = px(150.);
    pub const DENSITY: f32 = 0.35;
    pub const OPACITY: f32 = 0.06;
    pub const PULSE: f32 = 0.7;
    pub const PERIOD: Duration = Duration::from_secs(4);
    pub const TRAIL: Duration = Duration::from_millis(600);
    pub const REST: f32 = 0.5;
    pub const GLOW: f32 = 0.55;
    pub const TINT: f32 = 1.4;
    pub const CEILING: f32 = 0.85;
    pub const SCRAMBLE: f32 = 0.35;
}
