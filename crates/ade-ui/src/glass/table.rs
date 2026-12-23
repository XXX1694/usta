use super::body::{Body, Eye, Mark, Marks};

const PHONE_MARKS: Marks = Marks::of(&[
    Mark::left(0.398, 0.085),
    Mark::left(0.55, 0.159),
    Mark::left(0.746, 0.159),
    Mark::right(0.652, 0.251),
]);
const HOME_MARKS: Marks = Marks::of(&[
    Mark::left(0.304, 0.09),
    Mark::left(0.501, 0.17),
    Mark::left(0.717, 0.17),
    Mark::right(0.501, 0.26),
]);
pub(super) const ANDROID_MARKS: Marks =
    Marks::of(&[Mark::right(0.62, 0.15), Mark::right(0.84, 0.28)]);
const NO_MARKS: Marks = Marks::of(&[]);

const ISLAND: Body = Body {
    corner: 0.154,
    outer: 0.199,
    side: 0.045,
    ends: 0.045,
    eye: Eye::Island,
    marks: PHONE_MARKS,
};
const EARLY_ISLAND: Body = Body {
    corner: 0.14,
    outer: 0.191,
    side: 0.053,
    ends: 0.053,
    ..ISLAND
};
const NOTCH: Body = Body {
    corner: 0.121,
    outer: 0.174,
    side: 0.056,
    ends: 0.056,
    eye: Eye::Notch,
    marks: PHONE_MARKS,
};
pub(super) const HOME_BUTTON: Body = Body {
    corner: 0.0,
    outer: 0.163,
    side: 0.075,
    ends: 0.296,
    eye: Eye::HomeButton,
    marks: HOME_MARKS,
};
const IPAD: Body = Body {
    corner: 0.022,
    outer: 0.094,
    side: 0.056,
    ends: 0.056,
    eye: Eye::None,
    marks: NO_MARKS,
};
const IPAD_WITH_HOME: Body = Body {
    corner: 0.0,
    outer: 0.062,
    side: 0.061,
    ends: 0.108,
    eye: Eye::HomeButton,
    marks: NO_MARKS,
};
pub(super) const HOLE: Body = Body {
    corner: 0.085,
    outer: 0.133,
    side: 0.047,
    ends: 0.048,
    eye: Eye::Hole,
    marks: ANDROID_MARKS,
};
pub(super) const TABLET: Body = Body {
    corner: 0.02,
    outer: 0.07,
    side: 0.05,
    ends: 0.05,
    eye: Eye::None,
    marks: NO_MARKS,
};
pub(super) const PLAIN: Body = Body {
    corner: 0.03,
    outer: 0.065,
    side: 0.035,
    ends: 0.035,
    eye: Eye::None,
    marks: NO_MARKS,
};
pub(super) const PAGE: Body = Body {
    corner: 0.01,
    outer: 0.01,
    side: 0.0,
    ends: 0.0,
    eye: Eye::None,
    marks: NO_MARKS,
};

pub(super) const NATIVE: &[((u32, u32), Body)] = &[
    ((1206, 2622), ISLAND),
    ((1320, 2868), ISLAND),
    ((1260, 2736), ISLAND),
    ((1179, 2556), EARLY_ISLAND),
    ((1290, 2796), EARLY_ISLAND),
    ((1170, 2532), NOTCH),
    ((1284, 2778), NOTCH),
    ((1080, 2340), NOTCH),
    ((1125, 2436), NOTCH),
    ((1242, 2688), NOTCH),
    ((828, 1792), NOTCH),
    ((750, 1334), HOME_BUTTON),
    ((1242, 2208), HOME_BUTTON),
    ((640, 1136), HOME_BUTTON),
    ((1536, 2048), IPAD_WITH_HOME),
    ((1620, 2160), IPAD_WITH_HOME),
    ((1668, 2224), IPAD_WITH_HOME),
    ((1640, 2360), IPAD),
    ((1668, 2388), IPAD),
    ((1668, 2420), IPAD),
    ((1488, 2266), IPAD),
    ((2048, 2732), IPAD),
    ((2064, 2752), IPAD),
];
