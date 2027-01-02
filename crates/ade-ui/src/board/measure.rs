use gpui_kit::{Pixels, px};

use crate::tokens::{board, leaf, space};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub edge: Pixels,
    pub steps: Pixels,
    pub lane: Pixels,
    pub screen: Pixels,
    pub all_lanes: Pixels,
    pub seen: Pixels,
}

impl Grid {
    pub fn of(center: Pixels, lanes: usize, has_a_phone: bool) -> Self {
        let edge = if center >= leaf::ANNOTATED {
            space::S8
        } else {
            space::S5
        };
        let count = lanes.max(1) as f32;
        let whole = center - edge * 2.;
        let least =
            (whole * board::STEPS_SHARE).clamp(board::STEPS.start.px(), board::STEPS.end.px());
        let fair = (whole - least - board::GAP * count) / count;
        let lane = fair
            .clamp(board::LANE.start.px(), board::LANE.end.px())
            .floor();
        let left = whole - (lane + board::GAP) * count;
        let steps = left.clamp(least, board::STEPS.end.px()).floor();
        let seen = whole - steps - board::GAP;
        let lane = in_whole_lanes(lane, seen, count);
        let share = if has_a_phone {
            board::PHONE
        } else {
            board::PAGE
        };
        Self {
            edge,
            steps,
            lane,
            screen: px((f32::from(lane) / share).round()),
            all_lanes: lane * count + board::GAP * (count - 1.),
            seen,
        }
    }

    pub fn is_too_wide(&self) -> bool {
        self.all_lanes > self.seen
    }
}

fn in_whole_lanes(lane: Pixels, room: Pixels, lanes: f32) -> Pixels {
    let fit = ((room + board::GAP) / (lane + board::GAP)).floor();
    if fit >= lanes || fit < 1. {
        return lane;
    }
    let wide = ((room + board::GAP) / fit - board::GAP).floor();
    wide.min(board::LANE.end.px())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_lanes_stand_side_by_side_in_a_usual_window_and_more_scroll() {
        let center = px(1176.);
        let six = Grid::of(center, 6, true);
        assert!(!six.is_too_wide(), "{six:?}");
        assert!(six.steps >= board::STEPS.start);
        assert!(Grid::of(center, 8, true).is_too_wide());
        assert!(Grid::of(px(616.), 6, true).is_too_wide());
    }

    #[test]
    fn lanes_that_scroll_are_cut_between_two_of_them() {
        for (center, lanes) in [(846., 6), (700., 6), (1176., 8), (1424., 12)] {
            let grid = Grid::of(px(center), lanes, true);
            assert!(grid.is_too_wide(), "{grid:?}");
            let one = grid.lane + board::GAP;
            let whole = ((grid.seen + board::GAP) / one).floor();
            let left = grid.seen - (one * whole - board::GAP);
            assert!(
                left >= Pixels::ZERO && left < px(whole),
                "{center}: {grid:?}"
            );
        }
    }

    #[test]
    fn two_lanes_leave_the_room_to_the_words() {
        let two = Grid::of(px(1176.), 2, true);
        assert_eq!(two.lane, board::LANE.end);
        assert_eq!(two.steps, board::STEPS.end);
        let narrow = Grid::of(px(616.), 2, true);
        assert!(!narrow.is_too_wide(), "{narrow:?}");
    }

    #[test]
    fn a_page_alone_does_not_leave_the_height_of_a_phone_empty() {
        let phone = Grid::of(px(1176.), 3, true);
        let page = Grid::of(px(1176.), 3, false);
        assert!(page.screen < phone.screen / 2.);
    }
}
