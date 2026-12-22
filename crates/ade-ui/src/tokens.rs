use std::sync::{Arc, LazyLock};

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, BoxShadow, FontFeatures, FontWeight, Hsla, Pixels, Rgba, Styled, point, px};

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
}

pub mod size {
    use gpui_kit::{Pixels, px};

    pub const ICON: Pixels = px(16.);
    pub const ICON_SM: Pixels = px(14.);
    pub const DOT: Pixels = px(8.);
    pub const NODE: Pixels = px(10.);
    pub const ROW_SM: Pixels = px(28.);
    pub const NOW_LINE: Pixels = px(18.);
    pub const ROW: Pixels = px(32.);
    pub const ROW_LG: Pixels = px(36.);
    pub const ROW_XL: Pixels = px(40.);
    pub const SUBBAR: Pixels = px(44.);
    pub const HEAD: Pixels = px(52.);
    pub const ROW_TWO: Pixels = px(48.);
    pub const ROW_INBOX: Pixels = px(64.);
    pub const KEY: Pixels = px(20.);
    pub const FIELD_INSET: Pixels = px(10.);
    pub const DIGIT: Pixels = px(8.);
    pub const STRIPE: Pixels = px(2.);
    pub const SIGN: Pixels = px(16.);
    pub const CODE_LINE: Pixels = px(20.);
    pub const META_LINE: Pixels = px(18.);
    pub const CAPTION_LINE: Pixels = px(16.);
    pub const TITLE_LINE: Pixels = px(22.);
    pub const HEADLINE: Pixels = px(24.);
    pub const LIVING_LINE: Pixels = px(24.);
    pub const DISPLAY_LINE: Pixels = px(42.);
    pub const PROSE_LINE: Pixels = px(27.);
    pub const CHAPTER_LINE: Pixels = px(30.);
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

pub mod radius {
    use gpui_kit::{Pixels, px};

    pub const SM: Pixels = px(3.);
    pub const MD: Pixels = px(5.);
    pub const LG: Pixels = px(7.);
    pub const XL: Pixels = px(12.);
}

static TABULAR: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)])));

const ASCENT_OVER_DESCENT: f32 = 0.3557;

pub fn drop_to_baseline(note: Pixels, text: Pixels) -> Pixels {
    (text - note) * ASCENT_OVER_DESCENT
}

pub mod face {
    use gpui_kit::{Pixels, px};

    pub const NOTE: Pixels = px(12.);
    pub const META: Pixels = px(13.);
    pub const BODY: Pixels = px(14.);
    pub const LIVING: Pixels = px(15.);
    pub const PROSE: Pixels = px(16.);
    pub const TITLE: Pixels = px(17.);
    pub const CHAPTER: Pixels = px(20.);
    pub const DISPLAY: Pixels = px(34.);
}

pub trait Type: Styled + Sized {
    fn set_in(self, size: f32, line: f32, weight: FontWeight) -> Self {
        self.text_size(px(size))
            .line_height(px(line))
            .font_weight(weight)
    }

    fn tabular(self) -> Self {
        self.font_features(TABULAR.clone())
    }

    fn type_note(self) -> Self {
        self.set_in(12., 18., FontWeight::NORMAL).tabular()
    }

    fn type_caption(self) -> Self {
        self.set_in(12., 16., FontWeight::NORMAL)
    }

    fn type_meta(self) -> Self {
        self.set_in(13., 18., FontWeight::NORMAL)
    }

    fn type_body(self) -> Self {
        self.set_in(14., 22., FontWeight::NORMAL)
    }

    fn type_living(self) -> Self {
        self.set_in(15., 24., FontWeight::NORMAL)
    }

    fn type_running_head(self) -> Self {
        self.set_in(14., 20., FontWeight::SEMIBOLD)
    }

    fn type_prose(self) -> Self {
        self.set_in(16., 27., FontWeight::NORMAL)
    }

    fn type_title(self) -> Self {
        self.set_in(17., 24., FontWeight::SEMIBOLD)
    }

    fn type_chapter(self) -> Self {
        self.set_in(20., 30., FontWeight::MEDIUM)
    }

    fn type_heading(self) -> Self {
        self.set_in(28., 36., FontWeight::SEMIBOLD)
    }

    fn type_display(self) -> Self {
        self.set_in(34., 42., FontWeight::SEMIBOLD)
    }

    fn type_code(self) -> Self {
        self.set_in(13., 20., FontWeight::NORMAL)
    }
}

impl<T: Styled> Type for T {}

pub mod motion {
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(120);
    pub const BASE: Duration = Duration::from_millis(160);
    pub const ROOM: Duration = Duration::from_millis(300);
    pub const DEVELOP: Duration = Duration::from_millis(420);
    pub const TURN: Duration = Duration::from_millis(240);
    pub const STAGGER: Duration = Duration::from_millis(70);
    pub const WORDS: Duration = Duration::from_millis(420);
    pub const WORD_STEP: Duration = Duration::from_millis(28);
    pub const STEP: Duration = Duration::from_millis(40);
    pub const EMBERS: Duration = Duration::from_millis(2_400);
    pub const SHIMMER: Duration = Duration::from_millis(2_400);
    pub const VERB: Duration = Duration::from_millis(3_200);
    pub const FRESH: Duration = Duration::from_millis(600);
    pub const CALM: Duration = Duration::from_millis(120);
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
pub const IDLE_MIX: f32 = 0.86;
pub const TRACK_MIX: f32 = 0.3;
pub const SOFT_MIX: f32 = 0.55;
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

const CONTACT: f32 = 0.30;
const CAST: f32 = 0.26;

pub fn resting(cx: &App) -> Vec<BoxShadow> {
    let shade = cx.theme().overlay.opacity(1.0);
    let cast = |alpha: f32, down: f32, blur: f32| BoxShadow {
        offset: point(px(0.), px(down)),
        ..shadow(shade.opacity(alpha), px(blur), px(0.))
    };
    vec![cast(CONTACT, 1., 2.), cast(CAST, 10., 28.)]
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

pub mod markdown {
    use gpui_kit::{Pixels, px};

    pub const HEADINGS: [(Pixels, Pixels); 3] =
        [(px(24.), px(32.)), (px(20.), px(28.)), (px(17.), px(27.))];
    pub const INLINE_CODE: Pixels = px(14.4);
    pub const CELL: Pixels = px(5.);
}

pub mod toc {
    pub const LOGO: f32 = 0.85;
    pub const HOVERED: f32 = 0.5;
}

pub mod sheet {
    use gpui_kit::{Pixels, px};

    pub const MEASURE: Pixels = px(544.);
    pub const EDGE: Pixels = px(24.);
    pub const GAP: Pixels = px(20.);
    pub const MARGIN: Pixels = px(92.);
    pub const MARGIN_WIDE: Pixels = px(128.);
    pub const SLIP: Pixels = px(20.);
    pub const SLIP_END: Pixels = px(12.);
    pub const RULE: Pixels = px(2.);
    pub const RULE_HANG: Pixels = px(14.);
    pub const HALF: Pixels = px(13.);
    pub const ENTRY: Pixels = px(26.);
    pub const CHAPTER: Pixels = px(48.);
    pub const ANNOTATED: Pixels = px(620.);
    pub const WIDE: Pixels = px(800.);
}

pub mod leaf {
    use gpui_kit::{Pixels, px};

    pub const PAGE: Pixels = px(912.);
    pub const MARGIN: Pixels = px(132.);
    pub const GAP: Pixels = px(24.);
    pub const TOP: Pixels = px(28.);
    pub const SECTION: Pixels = px(30.);
    pub const REACH: Pixels = px(24.);
    pub const ANNOTATED: Pixels = px(760.);
    pub const ENTRY: Pixels = px(14.);
    pub const HOVER: f32 = 0.6;
}

pub mod phone {
    use gpui_kit::{Pixels, px};

    pub const BEZEL: f32 = 0.032;
    pub const CORNER: f32 = 0.137;
    pub const LINE: Pixels = px(1.25);
    pub const KEY_GAP: Pixels = px(1.5);
    pub const INK: f32 = 0.85;
    pub const TALL: f32 = 1.5;
    pub const ISLAND: (f32, f32, f32) = (0.30, 0.089, 0.030);
    pub const HOLE: (f32, f32, f32) = (0.045, 0.045, 0.030);
    pub const LINE_FIRST: f32 = 0.35;
    pub const ROOM: Pixels = px(14.);
    pub const MARGIN: Pixels = px(76.);
    pub const LINES: usize = 2;
}

pub mod press {
    use gpui_kit::{Pixels, px};

    pub const DEPTH: Pixels = px(1.);
    pub const PAD: Pixels = px(9.4);
}

pub mod entry {
    use gpui_kit::{Pixels, px};

    pub const OVER: Pixels = px(2.);
    pub const UNDER: Pixels = px(2.);
    pub const APART: Pixels = px(6.);
}

pub mod tally {
    use gpui_kit::{Pixels, px};

    pub const STROKE: Pixels = px(1.5);
    pub const TALL: Pixels = px(9.);
    pub const GAP: Pixels = px(2.5);
    pub const FIVE: usize = 5;
    pub const MOST: usize = 20;
}

pub mod width {
    use gpui_kit::{Pixels, px};

    pub const TAG: Pixels = px(40.);
    pub const FIGURE: Pixels = px(52.);
    pub const SPENT: Pixels = px(32.);
    pub const LABEL: Pixels = px(96.);
    pub const FIELD: Pixels = px(160.);
    pub const NAME: Pixels = px(184.);
    pub const METER: Pixels = px(64.);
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
    pub const COMPOSER_ROOMY: Pixels = px(500.);
    pub const COMPOSER_TIGHT: Pixels = px(400.);
}

pub mod field {
    use std::time::Duration;

    use gpui_kit::{Pixels, px};

    pub const FONT: Pixels = px(12.);
    pub const LINE: Pixels = px(20.);
    pub const MARGIN: Pixels = px(10.);
    pub const LEAST: Pixels = px(90.);
    pub const DAWN: Pixels = px(70.);
    pub const FADE: Pixels = px(200.);
    pub const PANEL_SHARE: f32 = 0.27;
    pub const NOTES_SHARE: f32 = 0.5;
    pub const RADIUS: Pixels = px(150.);
    pub const DENSITY: f32 = 0.35;
    pub const OPACITY: f32 = 0.20;
    pub const PULSE: f32 = 0.7;
    pub const PERIOD: Duration = Duration::from_secs(4);
    pub const TRAIL: Duration = Duration::from_millis(600);
    pub const REST: f32 = 0.5;
    pub const GLOW: f32 = 0.55;
    pub const TINT: f32 = 1.4;
    pub const CEILING: f32 = 0.85;
    pub const SCRAMBLE: f32 = 0.35;
}
