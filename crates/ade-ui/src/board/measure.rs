use gpui_kit::{Pixels, px};

use crate::tokens::{board, leaf, space};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub edge: Pixels,
    pub steps: Pixels,
    pub lane: Pixels,
    pub screen: Pixels,
    pub all_lanes: Pixels,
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
        }
    }

    pub fn is_too_wide(&self, center: Pixels) -> bool {
        self.all_lanes > center - self.edge * 2. - self.steps - board::GAP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_lanes_stand_side_by_side_in_a_usual_window_and_more_scroll() {
        let center = px(1176.);
        let six = Grid::of(center, 6, true);
        assert!(!six.is_too_wide(center), "{six:?}");
        assert!(six.steps >= board::STEPS.start);
        assert!(Grid::of(center, 8, true).is_too_wide(center));
        assert!(Grid::of(px(616.), 6, true).is_too_wide(px(616.)));
    }

    #[test]
    fn two_lanes_leave_the_room_to_the_words() {
        let two = Grid::of(px(1176.), 2, true);
        assert_eq!(two.lane, board::LANE.end);
        assert_eq!(two.steps, board::STEPS.end);
        let narrow = Grid::of(px(616.), 2, true);
        assert!(!narrow.is_too_wide(px(616.)), "{narrow:?}");
    }

    #[test]
    fn a_page_alone_does_not_leave_the_height_of_a_phone_empty() {
        let phone = Grid::of(px(1176.), 3, true);
        let page = Grid::of(px(1176.), 3, false);
        assert!(page.screen < phone.screen / 2.);
    }
}
