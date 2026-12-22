use ade_devices::live::{Edge, Front, Shape, Turn};

use super::table::{HOLE, NATIVE, PAGE, PLAIN, TABLET};

const A_HOME_BUTTON: f32 = 1.5;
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
    pub edge: Edge,
    pub from: f32,
    pub length: f32,
}

impl Mark {
    pub(super) const fn left(from: f32, length: f32) -> Self {
        Self {
            edge: Edge::Left,
            from,
            length,
        }
    }

    pub(super) const fn right(from: f32, length: f32) -> Self {
        Self {
            edge: Edge::Right,
            from,
            length,
        }
    }
}

const MOST_MARKS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Marks {
    all: [Mark; MOST_MARKS],
    count: usize,
}

impl Marks {
    pub(super) const fn of(marks: &[Mark]) -> Self {
        let mut all = [Mark::left(0.0, 0.0); MOST_MARKS];
        let mut count = 0;
        while count < marks.len() && count < MOST_MARKS {
            all[count] = marks[count];
            count += 1;
        }
        Self { all, count }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &Mark> {
        self.all.iter().take(self.count)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Body {
    pub corner: f32,
    pub outer: f32,
    pub side: f32,
    pub ends: f32,
    pub eye: Eye,
    pub marks: Marks,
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

    pub(super) fn body_of(self, shape: Option<&Shape>, shown: (u32, u32), masked: bool) -> Body {
        let usual = self.body(shown);
        let measured = shape.filter(|shape| shape.outer_corner > 0.0 || shape.bezel.left > 0.0);
        measured.map_or(usual, |shape| usual.measured(self, shape, masked))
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
    fn measured(self, family: Family, shape: &Shape, masked: bool) -> Self {
        let unit = shape.screen.0.min(shape.screen.1);
        if unit <= 0.0 {
            return self;
        }
        let bezel = shape.bezel;
        let side = (bezel.left + bezel.right) / 2.0 / unit;
        let ends = (bezel.top + bezel.bottom) / 2.0 / unit;
        let eye = match shape.front {
            Front::Island if masked => Eye::None,
            Front::Island => Eye::Island,
            Front::Notch => Eye::Notch,
            Front::Plain if family == Family::Android => self.eye,
            Front::Plain if ends > side * A_HOME_BUTTON => Eye::HomeButton,
            Front::Plain => Eye::None,
        };
        let marks: Vec<Mark> = shape
            .buttons
            .iter()
            .map(|button| Mark {
                edge: button.edge,
                from: button.from / unit,
                length: button.length / unit,
            })
            .collect();
        Self {
            corner: shape.corner / unit,
            outer: shape.outer_corner / unit,
            side,
            ends,
            eye,
            marks: if marks.is_empty() {
                self.marks
            } else {
                Marks::of(&marks)
            },
        }
    }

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
    use ade_devices::live::{Bezel, SideButton};

    use super::super::table::{ANDROID_MARKS, HOME_BUTTON};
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

    fn measured_phone(front: Front) -> Shape {
        let button = |edge, from, length| SideButton {
            name: String::new(),
            edge,
            from,
            length,
        };
        Shape {
            screen: (402.0, 874.0),
            corner: 62.0,
            front,
            bezel: Bezel {
                left: 18.0,
                right: 18.0,
                top: 18.0,
                bottom: 18.0,
            },
            outer_corner: 80.0,
            buttons: vec![
                button(Edge::Left, 160.0, 34.0),
                button(Edge::Top, 200.0, 64.0),
            ],
        }
    }

    #[test]
    fn a_measured_shape_wins_over_the_table_and_agrees_with_it() {
        let shape = measured_phone(Front::Island);
        let table = Family::Apple.body(PHONE);
        let masked = Family::Apple.body_of(Some(&shape), (90, 400), true);
        assert_eq!(masked.eye, Eye::None, "the picture has the island already");
        let bare = Family::Apple.body_of(Some(&shape), PHONE, false);
        assert_eq!(bare.eye, Eye::Island);
        for (measured, known) in [
            (bare.corner, table.corner),
            (bare.outer, table.outer),
            (bare.side, table.side),
        ] {
            assert!((measured - known).abs() < 0.001, "{measured} {known}");
        }
        assert_eq!(bare.marks.iter().count(), 2);
        assert_eq!(
            bare.marks.iter().last().map(|mark| mark.edge),
            Some(Edge::Top)
        );

        let android = Shape {
            buttons: Vec::new(),
            ..measured_phone(Front::Plain)
        };
        let body = Family::Android.body_of(Some(&android), (1280, 2856), true);
        assert_eq!((body.eye, body.marks), (Eye::Hole, ANDROID_MARKS));

        let unknown = Shape {
            bezel: Bezel::default(),
            outer_corner: 0.0,
            ..shape
        };
        assert_eq!(Family::Apple.body_of(Some(&unknown), PHONE, true), table);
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
