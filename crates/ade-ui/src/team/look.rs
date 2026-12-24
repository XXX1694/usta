use std::sync::LazyLock;

use super::plan::text_left;
use crate::tokens::team;

const NAMED: &str = "USTA_LOOK";

static CHOSEN: LazyLock<Look> = LazyLock::new(|| match std::env::var(NAMED).as_deref() {
    Ok("b") => Look::B,
    Ok("c") => Look::C,
    _ => Look::A,
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    A,
    B,
    C,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Icon {
    InTheBar,
    AheadOfTheBars,
    OnlyInTheTree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ruler {
    Lines,
    Words,
    Nothing,
}

impl Look {
    pub(super) fn chosen() -> Self {
        *CHOSEN
    }

    pub(super) fn row(self) -> f32 {
        match self {
            Look::A | Look::B => team::ROOMY,
            Look::C => team::TIGHT,
        }
    }

    pub(super) fn tells_every_task(self) -> bool {
        self != Look::C
    }

    pub(super) fn wears_its_state(self) -> bool {
        self == Look::B
    }

    pub(super) fn text_left(self, depth: usize) -> f32 {
        let air = if self.wears_its_state() {
            team::WORN_AIR
        } else {
            0.0
        };
        text_left(depth) + air
    }

    pub(super) fn icon(self) -> Icon {
        match self {
            Look::A => Icon::InTheBar,
            Look::B => Icon::AheadOfTheBars,
            Look::C => Icon::OnlyInTheTree,
        }
    }

    pub(super) fn ruler(self) -> Ruler {
        match self {
            Look::A => Ruler::Lines,
            Look::B => Ruler::Nothing,
            Look::C => Ruler::Words,
        }
    }

    pub(super) fn bar(self, row: f32) -> (f32, f32) {
        match self {
            Look::A => (row - 8., 6.),
            Look::B => (row - 10., (row - 10.) / 2.),
            Look::C => (row - 4., 4.),
        }
    }
}
