use std::sync::{Arc, LazyLock};

use gpui_kit::{BoxShadow, FontFeatures, FontWeight, Hsla, Pixels, Rgba, Styled, point, px};

pub mod answer;
pub mod bar;
pub mod before;
pub mod beside;
pub mod broke;
pub mod commits;
pub mod crew;
pub mod cursor;
pub mod drawing;
pub mod feather;
pub mod folio;
pub mod glance;
pub mod gutter;
pub mod home;
pub mod hunt;
pub mod island;
pub mod isle;
pub mod kit;
pub mod leaf;
pub mod markdown;
pub mod motion;
pub mod news;
pub mod night;
pub mod offers;
pub mod radius;
pub mod reading;
pub mod review;
pub mod road;
pub mod scale;
pub mod scan;
pub mod score;
pub mod services;
pub mod share;
pub mod shelf;
pub mod sign;
pub mod strip;
pub mod team;
pub mod toc;
pub mod tree;
pub mod usage;
pub mod variants;
pub mod waits;
pub mod welcome;
pub mod workline;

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
    pub const GLYPH: Pixels = px(9.);
    pub const CARD: Pixels = S4;
    pub const CARD_GAP: Pixels = S2;
}

pub mod size {
    use gpui_kit::{Pixels, px};

    use super::scale::{Size, at};

    pub const ICON: Size = at(16.);
    pub const ICON_SM: Size = at(14.);
    pub const MARK: Size = at(20.);
    pub const DOT: Pixels = px(8.);
    pub const ROW_SM: Size = at(28.).breathes(24., 32.);
    pub const ROW: Size = at(32.).breathes(28., 36.);
    pub const CHECK: Size = at(34.).breathes(30., 38.);
    pub const ROW_LG: Size = at(36.).breathes(32., 40.);
    pub const ROW_XL: Size = at(40.);
    pub const SUBBAR: Size = at(44.);
    pub const HEAD: Pixels = px(52.);
    pub const ISLAND_AIR: Pixels = px(16.);
    pub const NAME_LINE: Size = at(20.);
    pub const ROW_TWO: Size = at(48.).breathes(44., 54.);
    pub const KEY: Size = at(20.);
    pub const FIELD_INSET: Pixels = px(10.);
    pub const DIGIT: Size = at(8.);
    pub const STRIPE: Pixels = px(2.);
    pub const SIGN: Size = at(16.);
    pub const CODE_LINE: Size = at(20.).breathes(18., 22.);
    pub const META_LINE: Size = at(18.);
    pub const CAPTION_LINE: Size = at(16.);
    pub const BODY_LINE: Size = at(22.);
    pub const QUESTION_LINE: Size = at(34.);
    pub const TITLE_LINE: Size = at(22.);
    pub const HEADLINE: Size = at(24.);
    pub const LIVING_LINE: Size = at(24.);
    pub const DISPLAY_LINE: Size = at(42.);
    pub const PROSE_LINE: Size = at(27.).breathes(24., 30.);
    pub const CHAPTER_LINE: Size = at(24.);
    pub const ASKED: Size = at(320.);
    pub const PLAN: Size = at(400.);
    pub const ASKED_LEAST: Size = at(96.);
    pub const AROUND_ASKED: Size = at(286.);
    pub const AROUND_TOLD: Size = at(380.);
    pub const AROUND_LID: Size = at(300.);
    pub const LOGO: Size = at(28.);
    pub const TILE: Size = at(40.);
    pub const THUMB: Size = at(16.);
    pub const TRACK: Pixels = px(4.);

    pub fn island_head() -> Pixels {
        (ISLAND_AIR + NAME_LINE + CAPTION_LINE).round()
    }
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
    pub const WHEEL_LINE: Pixels = px(24.);
    pub const STILL_AFTER: Duration = Duration::from_millis(1_000);
    pub const COVER: f32 = 0.3;
    pub const ISLAND: (f32, f32, f32) = (0.311, 0.092, 0.035);
    pub const NOTCH: (f32, f32, f32) = (0.42, 0.082, 0.051);
    pub const HOLE: (f32, f32) = (0.073, 0.079);
    pub const HOME: f32 = 0.176;
}

use self::scale::{Size, at};

static TABULAR: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)])));

const ASCENT_OVER_DESCENT: f32 = 0.3557;

pub fn tabular_figures() -> FontFeatures {
    TABULAR.clone()
}

pub fn drop_to_baseline(note: Size, text: impl Into<Pixels>) -> Pixels {
    (text.into() - note) * ASCENT_OVER_DESCENT
}

pub mod face {
    use super::scale::{Size, at};

    pub const NOTE: Size = at(12.);
    pub const META: Size = at(13.);
    pub const BODY: Size = at(14.);
    pub const PROSE: Size = at(16.);
    pub const TITLE: Size = at(17.);
    pub const CHAPTER: Size = at(15.);
    pub const OPENING: Size = at(20.);
    pub const HEADING: Size = at(28.);
    pub const DISPLAY: Size = at(34.);
}

pub trait Type: Styled + Sized {
    fn set_in(self, size: f32, line: f32, weight: FontWeight) -> Self {
        self.text_size(at(size))
            .line_height(at(line))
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
        self.set_in(15., 24., FontWeight::MEDIUM)
    }

    fn type_heading(self) -> Self {
        self.set_in(28., 36., FontWeight::SEMIBOLD)
    }

    fn type_opening(self) -> Self {
        self.set_in(26., 34., FontWeight::NORMAL)
    }

    fn type_display(self) -> Self {
        self.set_in(34., 42., FontWeight::SEMIBOLD)
    }

    fn type_code(self) -> Self {
        self.set_in(13., 20., FontWeight::NORMAL)
            .line_height(size::CODE_LINE)
    }
}

impl<T: Styled> Type for T {}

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

pub const DIM_ALPHA: f32 = 0.4;
pub const TRACK_MIX: f32 = 0.3;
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

pub fn inner_ring(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        inset: true,
        ..shadow(color, px(0.), RING)
    }]
}

pub mod sheet {
    use gpui_kit::{Pixels, px};

    use super::scale::{Size, at, by_density};

    pub const MEASURE: Size = at(600.);
    pub const EDGE: Pixels = px(24.);
    pub const GAP: Pixels = px(20.);
    pub const MARGIN: Size = at(48.);
    pub const SLIP: Pixels = px(20.);
    pub const SLIP_END: Pixels = px(12.);
    pub const RULE: Pixels = px(2.);
    pub const RULE_HANG: Pixels = px(14.);
    pub const ENTRY: Size = at(26.).breathes(24., 30.);
    pub const ANNOTATED: Size = at(620.);
    pub const SIGN: Pixels = px(20.);
    pub const LANE: Size = at(34.);
    pub const LANE_GAP: Pixels = px(18.);
    pub const LANE_EDGE: Pixels = px(4.);
    pub const INSIDE: Pixels = px(1.);
    pub const AIR_OVER_LETTERS: Pixels = px(6.);
    pub const ONE_OR_TWO_LINES: Size = at(64.);
    pub const LONG_WORD: Size = at(110.);

    pub fn half() -> Pixels {
        by_density([px(10.), px(13.), px(16.)])
    }

    pub fn chapter() -> Pixels {
        by_density([px(36.), px(48.), px(60.)])
    }
}

pub mod board {
    use std::ops::Range;

    use gpui_kit::{Pixels, px};

    use super::scale::{Size, at};

    pub const LANE: Range<Size> = at(136.)..at(188.);
    pub const GAP: Pixels = px(12.);
    pub const STEPS: Range<Size> = at(188.)..at(460.);
    pub const STEPS_SHARE: f32 = 0.2;
    pub const PHONE: f32 = 0.47;
    pub const PAGE: f32 = 1.5;
    pub const PICTURE: Range<Pixels> = px(240.)..px(360.);
    pub const PICTURE_SHARE: f32 = 0.42;
    pub const SAYS: Size = at(36.);
    pub const NUMBER: Size = at(18.);
    pub const EARLIER: usize = 6;
}

pub mod phone {
    use gpui_kit::{Pixels, px};

    pub const CAPTURE_WIDTH: Pixels = px(154.);
    pub const CAPTURE_HEIGHT: Pixels = px(96.);
    pub const ROOM: Pixels = px(14.);
    pub const LINES: usize = 2;
    pub const LEAST: Pixels = px(300.);
    pub const STAGE_SHARE: f32 = 0.75;
    pub const LEAST_UNFOLDED: f32 = 4.;
}

pub mod press {
    use gpui_kit::{Pixels, px};

    use super::scale::{Size, at};

    pub const PAD: Size = at(9.4);
    pub const PAD_SM: Size = at(7.5);
    pub const NEARER: Pixels = px(3.);
    pub const SLACK: Pixels = px(4.);
    pub const LETTERS: f32 = 0.875;
    pub const NOT_YET: f32 = 0.35;
    pub const TIGHT: Pixels = px(6.);
    pub const STOP: Size = at(52.);
    pub const DOTS: Size = at(34.);
    pub const ANSWER: Size = at(68.);
    pub const LASTING: Size = at(150.);
    pub const TALL: Size = at(32.);
}

pub mod width {
    use super::scale::{Size, at};

    pub const TAG: Size = at(40.);
    pub const FIGURE: Size = at(52.);
    pub const KNOWN: Size = at(280.);
    pub const LABEL: Size = at(96.);
    pub const WEEK: Size = at(44.);
    pub const FIELD: Size = at(160.);
    pub const NAME: Size = at(184.);
    pub const TIP: Size = at(440.);
    pub const LANE_ACTION: Size = at(72.);
    pub const LANE_STATE: Size = at(116.);
    pub const LANE_TOLD: Size = at(232.);
    pub const FOUND: Size = at(612.);
    pub const NOTE: Size = at(312.);
    pub const LANE: Size = at(370.);
    pub const SAMPLE: Size = at(480.);
    pub const CARD_SAMPLE: Size = at(760.);
    pub const POPOVER: Size = at(288.);
    pub const PHONE: Size = at(296.);
    pub const TOAST: Size = at(360.);
    pub const SIDE_TALK: Size = at(380.);
    pub const CHOICES: Size = at(464.);
    pub const EFFORT: Size = at(104.);
    pub const FOLDER: Size = at(88.);
    pub const LETTER: Size = at(7.);
    pub const COMPOSER_ROOMY: Size = at(500.);
    pub const COMPOSER_TIGHT: Size = at(400.);
}

pub mod field {
    use std::time::Duration;

    use gpui_kit::{Pixels, px};

    pub const FONT: Pixels = px(12.);
    pub const LINE: Pixels = px(20.);
    pub const MARGIN: Pixels = px(10.);
    pub const LEAST: Pixels = px(90.);
    pub const FADE: Pixels = px(200.);
    pub const NOTHING_SHARE: f32 = 0.27;
    pub const NOTES_SHARE: f32 = 0.5;
    pub const RADIUS: Pixels = px(150.);
    pub const DENSITY: f32 = 0.35;
    pub const PULSE: f32 = 0.7;
    pub const PERIOD: Duration = Duration::from_secs(4);
    pub const TRAIL: Duration = Duration::from_millis(600);
    pub const REST: f32 = 0.5;
    pub const TINT: f32 = 1.4;
    pub const CEILING: f32 = 0.85;
    pub const SCRAMBLE: f32 = 0.35;
}
