use ade_devices::live::Turn;

const PHONE_MARKS: &[Mark] = &[
    Mark::left(0.398, 0.085),
    Mark::left(0.55, 0.159),
    Mark::left(0.746, 0.159),
    Mark::right(0.652, 0.251),
];
const HOME_MARKS: &[Mark] = &[
    Mark::left(0.304, 0.09),
    Mark::left(0.501, 0.17),
    Mark::left(0.717, 0.17),
    Mark::right(0.501, 0.26),
];
const ANDROID_MARKS: &[Mark] = &[Mark::right(0.62, 0.15), Mark::right(0.84, 0.28)];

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
const HOME_BUTTON: Body = Body {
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
    marks: &[],
};
const IPAD_WITH_HOME: Body = Body {
    corner: 0.0,
    outer: 0.062,
    side: 0.061,
    ends: 0.108,
    eye: Eye::HomeButton,
    marks: &[],
};
const HOLE: Body = Body {
    corner: 0.085,
    outer: 0.133,
    side: 0.047,
    ends: 0.048,
    eye: Eye::Hole,
    marks: ANDROID_MARKS,
};
const TABLET: Body = Body {
    corner: 0.02,
    outer: 0.07,
    side: 0.05,
    ends: 0.05,
    eye: Eye::None,
    marks: &[],
};
const PLAIN: Body = Body {
    corner: 0.03,
    outer: 0.065,
    side: 0.035,
    ends: 0.035,
    eye: Eye::None,
    marks: &[],
};
const PAGE: Body = Body {
    corner: 0.01,
    outer: 0.01,
    side: 0.0,
    ends: 0.0,
    eye: Eye::None,
    marks: &[],
};

const NATIVE: &[((u32, u32), Body)] = &[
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
const TALL: f32 = 1.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Apple,
    Android,
    Page,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Eye {
    None,
    Island,
    Notch,
    Hole,
    HomeButton,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mark {
    pub on_the_left: bool,
    pub from: f32,
    pub length: f32,
}

impl Mark {
    const fn left(from: f32, length: f32) -> Self {
        Self {
            on_the_left: true,
            from,
            length,
        }
    }

    const fn right(from: f32, length: f32) -> Self {
        Self {
            on_the_left: false,
            from,
            length,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Body {
    pub corner: f32,
    pub outer: f32,
    pub side: f32,
    pub ends: f32,
    pub eye: Eye,
    pub marks: &'static [Mark],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Rect {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fit {
    pub body: Rect,
    pub picture: Rect,
    pub unit: f32,
}

impl Family {
    pub fn of(platform: &str) -> Self {
        match platform {
            "ios" => Family::Apple,
            "android" => Family::Android,
            "web" => Family::Page,
            _ => Family::Other,
        }
    }

    pub(super) fn usual_size(self) -> (u32, u32) {
        match self {
            Family::Apple => (1206, 2622),
            Family::Android => (1280, 2856),
            Family::Page | Family::Other => (1280, 800),
        }
    }

    pub(super) fn body(self, shown: (u32, u32)) -> Body {
        let native = (shown.0.min(shown.1), shown.0.max(shown.1));
        let tall = native.1 as f32 > native.0 as f32 * TALL;
        match self {
            Family::Page => PAGE,
            Family::Android if tall => HOLE,
            Family::Android => TABLET,
            Family::Apple => NATIVE
                .iter()
                .find(|(size, _)| *size == native)
                .map_or(PLAIN, |(_, body)| *body),
            Family::Other => PLAIN,
        }
    }
}

impl Body {
    pub(super) fn bezel(&self, held: Turn) -> (f32, f32) {
        if held.is_sideways() {
            (self.ends, self.side)
        } else {
            (self.side, self.ends)
        }
    }

    pub(super) fn fit(&self, room: (u32, u32), shown: (u32, u32), held: Turn) -> Option<Fit> {
        if room.0 == 0 || room.1 == 0 || shown.0 == 0 || shown.1 == 0 {
            return None;
        }
        let (width, height) = (shown.0 as f32, shown.1 as f32);
        let short = width.min(height);
        let (across, down) = self.bezel(held);
        let whole = (width + 2.0 * across * short, height + 2.0 * down * short);
        let scale = (room.0 as f32 / whole.0).min(room.1 as f32 / whole.1);
        let pixels = |length: f32| (length * scale).floor().max(1.0) as u32;
        let (picture_width, picture_height) = (pixels(width), pixels(height));
        let unit = short * scale;
        let bezel = |share: f32| (share * unit).round() as u32;
        let (across, down) = (bezel(across), bezel(down));
        let body_width = (picture_width + 2 * across).min(room.0);
        let body_height = (picture_height + 2 * down).min(room.1);
        let picture_width = body_width.saturating_sub(2 * across).max(1);
        let picture_height = body_height.saturating_sub(2 * down).max(1);
        let left = (room.0 - body_width) / 2;
        let top = (room.1 - body_height) / 2;
        Some(Fit {
            body: Rect {
                left,
                top,
                width: body_width,
                height: body_height,
            },
            picture: Rect {
                left: left + across,
                top: top + down,
                width: picture_width,
                height: picture_height,
            },
            unit,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: (u32, u32) = (1206, 2622);

    #[test]
    fn a_phone_keeps_its_aspect_and_stays_inside_the_room() {
        let body = Family::Apple.body(PHONE);
        assert_eq!(body.eye, Eye::Island);
        for room in [(900, 1400), (300, 1400), (1520, 400), (41, 37)] {
            let fit = body.fit(room, PHONE, Turn::Upright);
            let Some(Fit { body, picture, .. }) = fit else {
                panic!("a phone has a place in {room:?}");
            };
            assert!(body.left + body.width <= room.0, "{room:?}");
            assert!(body.top + body.height <= room.1, "{room:?}");
            assert!(picture.left >= body.left && picture.top >= body.top);
            let wanted = picture.width as f32 * 2622.0 / 1206.0;
            assert!((wanted - picture.height as f32).abs() <= 3.0, "{picture:?}");
        }
    }

    #[test]
    fn a_turned_phone_lies_on_its_side_with_the_same_body() {
        let lying = (2622, 1206);
        assert_eq!(Family::Apple.body(lying), Family::Apple.body(PHONE));
        let body = HOME_BUTTON;
        let fit = body.fit((1000, 1000), (1334, 750), Turn::Quarter);
        let Some(Fit { body, picture, .. }) = fit else {
            panic!("no place");
        };
        assert!(picture.left - body.left > picture.top - body.top);
        assert!(picture.width > picture.height);
    }

    #[test]
    fn an_unknown_model_gets_a_plain_body_and_no_room_gives_none() {
        assert_eq!(Family::Apple.body((90, 400)), PLAIN);
        assert_eq!(Family::Other.body((90, 400)), PLAIN);
        assert_eq!(Family::Android.body((1600, 2560)), TABLET);
        assert_eq!(Family::Android.body((1280, 2856)).eye, Eye::Hole);
        assert_eq!(Family::of("web").body((1280, 800)), PAGE);
        assert_eq!(PLAIN.fit((0, 10), PHONE, Turn::Upright), None);
        assert_eq!(PLAIN.fit((10, 10), (0, 0), Turn::Upright), None);
    }
}
