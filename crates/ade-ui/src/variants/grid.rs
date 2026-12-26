use gpui_kit::Pixels;

use crate::tokens::{leaf, space, variants as measure};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    pub(super) edge: Pixels,
    pub(super) names: Option<Pixels>,
    pub(super) column: Pixels,
}

impl Grid {
    pub(super) fn of(center: Pixels, columns: usize) -> Self {
        let edge = match center >= leaf::ANNOTATED {
            true => space::S8,
            false => space::S6,
        };
        let count = columns.max(1) as f32;
        let whole = center - edge * 2.;
        let fair = |room: Pixels| (room - measure::GAP * (count - 1.)) / count;
        let beside = fair(whole - measure::NAMES.px() - measure::GAP);
        let has_room = beside >= measure::LEAST.px();
        Self {
            edge,
            names: has_room.then(|| measure::NAMES.px()),
            column: match has_room {
                true => beside,
                false => fair(whole),
            },
        }
    }

    pub(super) fn picture(self) -> Pixels {
        self.column * measure::PICTURE_SHARE
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn three_and_four_stand_beside_their_names_in_a_large_window() {
        for columns in [2, 3, 4] {
            let grid = Grid::of(px(1176.), columns);
            assert!(grid.names.is_some(), "{columns}: {grid:?}");
            assert!(grid.column >= measure::LEAST.px());
        }
    }

    #[test]
    fn in_a_small_window_the_names_go_above_and_the_columns_take_their_room() {
        for (center, columns) in [(736., 4), (880., 4), (616., 3), (880., 3)] {
            let grid = Grid::of(px(center), columns);
            let taken = grid.column * columns as f32
                + measure::GAP * (columns as f32 - 1.)
                + grid.edge * 2.
                + grid
                    .names
                    .map_or(Pixels::ZERO, |names| names + measure::GAP);
            assert!((taken - px(center)).abs() < px(0.5), "{grid:?}");
        }
        assert!(Grid::of(px(880.), 4).names.is_none());
        assert!(Grid::of(px(616.), 3).names.is_none());
    }
}
