use gpui_kit::{BoxShadow, Hsla, Pixels, point, px};

pub const EDGE: Pixels = px(8.);
pub const GAP: Pixels = px(8.);
pub const GAP_TIGHT: Pixels = px(4.);
pub const TIGHT_UNDER: Pixels = px(1000.);
pub const COLUMN_LEAST: Pixels = px(264.);
pub const OVERVIEW: Pixels = px(400.);
pub const OVERVIEW_LEAST: Pixels = px(320.);
pub const DRAWN_FROM: Pixels = px(1424.);
pub const THREE_FROM: Pixels = px(984.);
pub const SHARES: [f32; 3] = [372., 324., 304.];
pub const PAD: Pixels = px(12.);
pub const OVER_SHADOW: Pixels = px(20.);
pub const OVER_DROP: Pixels = px(8.);
pub const COMMAND: Pixels = px(640.);
pub const COMMAND_HIGH: Pixels = px(56.);
pub const SETTLES_FROM: Pixels = px(8.);
pub const PALETTE_FROM_THE_TOP: f32 = 0.1;
pub const CHAT_KEEPS: f32 = 1. / 3.;

pub fn over_shadow(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: point(px(0.), OVER_DROP),
        blur_radius: OVER_SHADOW,
        spread_radius: px(0.),
        inset: false,
    }]
}

pub fn most_of_what_is_asked() -> f32 {
    1. - CHAT_KEEPS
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
