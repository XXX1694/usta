use gpui_kit::Pixels;

use crate::cockpit::Fit;
use crate::tokens::island::{self, Around, Place};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lies {
    pub(super) left: Around,
    pub(super) middle: Around,
    pub(super) right: Around,
}

impl Lies {
    pub(super) fn of(fit: Fit, window: Pixels, has_a_foot: bool) -> Self {
        let middle = Place::Middle {
            alone_left: !fit.sidebar,
            alone_right: !fit.panel,
        };
        Self {
            left: island::around(Place::Left, window, has_a_foot),
            middle: island::around(middle, window, has_a_foot),
            right: island::around(Place::Right, window, has_a_foot),
        }
    }

    pub(super) fn spare(window: Pixels) -> Pixels {
        island::EDGE - island::gap(window) / 2.
    }
}
