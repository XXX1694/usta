use gpui_kit::{BoxShadow, Hsla, Pixels, point, px};

pub const EDGE: Pixels = px(8.);
pub const GAP: Pixels = px(8.);
pub const GAP_TIGHT: Pixels = px(4.);
pub const TIGHT_UNDER: Pixels = px(1000.);
pub const OVER_SHADOW: Pixels = px(20.);
pub const OVER_DROP: Pixels = px(8.);

pub fn over_shadow(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: point(px(0.), OVER_DROP),
        blur_radius: OVER_SHADOW,
        spread_radius: px(0.),
        inset: false,
    }]
}

pub const LAMP: Pixels = px(30.);
pub const LAMP_SIDE: Pixels = px(44.);
pub const LAMP_FOOT: Pixels = px(40.);
pub const LAMP_SHARE: f32 = 0.42;
pub const LAMP_LEAST: Pixels = px(44.);
pub const LAMP_WHOLE: Pixels = px(143.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub side: Pixels,
    pub foot: Pixels,
    pub least: Pixels,
    pub blur: Pixels,
}

pub fn lamp(of_a_low_island: Option<Pixels>) -> Lamp {
    let share = of_a_low_island.map_or(1., |high| (high / LAMP_WHOLE).min(1.));
    Lamp {
        side: LAMP_SIDE * share,
        foot: LAMP_FOOT * share,
        least: LAMP_LEAST * share,
        blur: LAMP * share,
    }
}

pub fn lamp_light(color: Hsla, blur: Pixels) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: blur,
        spread_radius: px(0.),
        inset: false,
    }]
}

pub fn gap(window: Pixels) -> Pixels {
    match window < TIGHT_UNDER {
        true => GAP_TIGHT,
        false => GAP,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    pub left: Pixels,
    pub right: Pixels,
    pub top: Pixels,
    pub bottom: Pixels,
}

impl Around {
    pub fn across(self) -> Pixels {
        self.left + self.right
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Left,
    Middle { alone_left: bool, alone_right: bool },
    Right,
}

pub fn around(place: Place, window: Pixels, has_a_foot: bool) -> Around {
    let half = gap(window) / 2.;
    let (left, right) = match place {
        Place::Left => (EDGE, half),
        Place::Right => (half, EDGE),
        Place::Middle {
            alone_left,
            alone_right,
        } => {
            let side = |alone: bool| if alone { EDGE } else { half };
            (side(alone_left), side(alone_right))
        }
    };
    let bottom = match has_a_foot {
        true => gap(window),
        false => EDGE,
    };
    Around {
        left,
        right,
        top: EDGE,
        bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn islands_keep_eight_from_the_window_and_from_each_other() {
        let wide = px(1440.);
        let left = around(Place::Left, wide, false);
        let middle = around(
            Place::Middle {
                alone_left: false,
                alone_right: false,
            },
            wide,
            false,
        );
        let right = around(Place::Right, wide, false);
        assert_eq!((left.left, right.right), (EDGE, EDGE));
        assert_eq!(left.right + middle.left, GAP);
        assert_eq!(middle.right + right.left, GAP);
        assert_eq!((left.top, left.bottom), (EDGE, EDGE));
        let alone = around(
            Place::Middle {
                alone_left: true,
                alone_right: true,
            },
            wide,
            true,
        );
        assert_eq!((alone.across(), alone.bottom), (EDGE * 2., GAP));
    }

    #[test]
    fn the_lamp_of_a_low_island_is_the_same_lamp_made_smaller() {
        let whole = lamp(None);
        assert_eq!((whole.side, whole.foot), (LAMP_SIDE, LAMP_FOOT));
        assert_eq!((whole.blur, whole.least), (LAMP, LAMP_LEAST));
        assert_eq!(lamp(Some(LAMP_WHOLE * 2.)), whole, "never larger");
        let low = lamp(Some(LAMP_WHOLE / 2.));
        assert_eq!((low.side, low.foot), (LAMP_SIDE / 2., LAMP_FOOT / 2.));
        assert_eq!(low.blur, LAMP / 2.);
        let light = lamp_light(gpui_kit::white(), low.blur);
        assert_eq!(light.len(), 1, "one light");
        assert!(!light[0].inset && light[0].spread_radius == px(0.));
        assert_eq!(light[0].offset, point(px(0.), px(0.)), "it lies still");
        for lamp in [whole, low] {
            assert!(lamp.foot > lamp.blur && lamp.side > lamp.blur);
        }
    }

    #[test]
    fn a_narrow_window_keeps_its_edge_and_halves_the_gap() {
        let narrow = px(880.);
        let left = around(Place::Left, narrow, true);
        let right = around(Place::Right, narrow, true);
        assert_eq!(left.right + right.left, GAP_TIGHT);
        assert_eq!((left.left, right.right), (EDGE, EDGE));
        assert_eq!(left.bottom, GAP_TIGHT);
        assert_eq!(gap(TIGHT_UNDER), GAP);
    }
}
