use gpui_kit::{Pixels, Window};

use super::leaf::{Columns, Leaf};
use crate::cockpit::HomeKey;
use crate::tokens::scale::scale;
use crate::tokens::{home, island};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Lane {
    Needs,
    Working,
    Ready,
}

impl Lane {
    pub(super) const ALL: [Lane; 3] = [Lane::Needs, Lane::Working, Lane::Ready];

    pub(super) fn of(key: HomeKey) -> Self {
        match key {
            HomeKey::NeedsYou => Lane::Needs,
            HomeKey::Working => Lane::Working,
            HomeKey::Review | HomeKey::Away | HomeKey::Idle => Lane::Ready,
        }
    }

    pub(super) fn key(self) -> HomeKey {
        match self {
            Lane::Needs => HomeKey::NeedsYou,
            Lane::Working => HomeKey::Working,
            Lane::Ready => HomeKey::Review,
        }
    }

    pub(super) fn at(self) -> usize {
        match self {
            Lane::Needs => 0,
            Lane::Working => 1,
            Lane::Ready => 2,
        }
    }
}

const OF_THE_TEXT: f32 = 0.75;

pub(super) fn with_the_text(overview: Pixels) -> Pixels {
    let grown = (scale().max(1.) - 1.) * OF_THE_TEXT;
    (overview * (1. + grown)).round()
}

fn narrowest_share() -> f32 {
    let all: f32 = island::SHARES.iter().sum();
    island::SHARES.into_iter().fold(all, f32::min) / all
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lay {
    pub(super) across: usize,
    pub(super) widths: [Pixels; 3],
    pub(super) overview: Option<Pixels>,
    pub(super) gap: Pixels,
    pub(super) whole: Pixels,
}

impl Lay {
    pub(super) fn alone(room: Pixels, gap: Pixels) -> Self {
        Self {
            across: 1,
            widths: [room; 3],
            overview: None,
            gap,
            whole: room,
        }
    }

    pub(super) fn of(room: Pixels, gap: Pixels) -> Self {
        let gaps = gap * Lane::ALL.len() as f32;
        let three = island::COLUMN_LEAST * Lane::ALL.len() as f32 + gaps;
        let as_drawn = island::COLUMN_LEAST / narrowest_share() + gaps;
        let overview = if room >= island::DRAWN_FROM {
            Some((island::OVERVIEW, as_drawn))
        } else if room >= island::OVERVIEW_LEAST + three {
            Some((island::OVERVIEW_LEAST, three))
        } else {
            None
        };
        let overview = overview.map(|(usual, lanes)| {
            let most = (room - lanes).floor().max(usual);
            with_the_text(usual).min(most)
        });
        Self::beside(room, gap, overview)
    }

    pub(super) fn lanes_alone(room: Pixels, gap: Pixels) -> Self {
        Self::beside(room, gap, None)
    }

    fn beside(room: Pixels, gap: Pixels, overview: Option<Pixels>) -> Self {
        let whole = match overview {
            Some(overview) => room - overview - gap,
            None => room,
        };
        let across = if overview.is_some() || whole >= island::THREE_FROM {
            3
        } else if whole >= island::COLUMN_LEAST * 2. + gap {
            2
        } else {
            1
        };
        let widths = match across {
            3 if room >= island::DRAWN_FROM => {
                let shared = whole - gap * 2.;
                let all: f32 = island::SHARES.iter().sum();
                island::SHARES.map(|share| (shared * (share / all)).floor())
            }
            3 => [((whole - gap * 2.) / 3.).floor(); 3],
            2 => [((whole - gap) / 2.).floor(); 3],
            _ => [whole; 3],
        };
        Self {
            across,
            widths,
            overview,
            gap,
            whole,
        }
    }

    pub(super) fn width(&self, lane: Lane) -> Pixels {
        self.widths[lane.at()]
    }

    fn told_in(text: Pixels, leaf: Leaf, window: &Window) -> Columns {
        Columns {
            leaf,
            text,
            title: text * home::TITLE_SHARE,
            is_low: window.viewport_size().height < home::LOW.px(),
        }
    }

    pub(super) fn columns(&self, lane: Lane, window: &Window) -> Columns {
        let text = self.width(lane) - home::AROUND_A_LINE;
        Self::told_in(text, Leaf::Plain, window)
    }

    pub(super) fn narrowest(&self, window: &Window) -> Columns {
        let narrowest = Lane::ALL.map(|lane| self.width(lane));
        let narrowest = narrowest.into_iter();
        let narrowest = narrowest.fold(self.whole, |least, width| least.min(width));
        Self::told_in(narrowest - home::AROUND_A_LINE, Leaf::Plain, window)
    }

    pub(super) fn band(&self, window: &Window) -> Columns {
        let text = self.whole - home::AROUND_A_LINE;
        Self::told_in(text, Leaf::of(text), window)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;
    use crate::tokens::scale::set_scale;

    fn of_a_window(window: f32) -> Lay {
        let window = px(window);
        Lay::of(window - island::EDGE * 2., island::gap(window))
    }

    #[test]
    fn a_wide_window_lays_the_three_columns_and_the_overview_as_drawn() {
        let lay = of_a_window(1440.);
        assert_eq!((lay.across, lay.overview), (3, Some(island::OVERVIEW)));
        let [needs, working, ready] = lay.widths;
        assert!(needs > working && working > ready, "{:?}", lay.widths);
        assert!((needs - px(372.)).abs() < px(2.), "{needs:?}");
        assert!((ready - px(304.)).abs() < px(2.), "{ready:?}");
        let taken = needs + working + ready + lay.gap * 3. + island::OVERVIEW;
        assert!(taken <= px(1424.) && taken > px(1421.), "{taken:?}");
    }

    #[test]
    fn a_narrower_window_narrows_the_overview_and_no_column_falls_under_its_least() {
        for window in [1439., 1300., 1184.] {
            let lay = of_a_window(window);
            assert_eq!(lay.overview, Some(island::OVERVIEW_LEAST), "{window}");
            assert_eq!(lay.across, 3, "{window}");
            assert_eq!(lay.widths[0], lay.widths[2], "they share the rest");
            assert!(lay.widths[0] >= island::COLUMN_LEAST, "{window}");
        }
    }

    #[test]
    fn the_overview_grows_with_the_text_while_every_lane_keeps_its_least() {
        for (percent, window, overview) in [
            (1.3, 1440., 490.),
            (1.1, 1440., 430.),
            (1.3, 1184., 352.),
            (1.3, 1300., 392.),
            (0.9, 1440., 400.),
        ] {
            set_scale(percent);
            let lay = of_a_window(window);
            set_scale(1.);
            assert_eq!(lay.overview, Some(px(overview)), "{percent} at {window}");
            let least = lay.widths.into_iter().fold(lay.whole, Pixels::min);
            assert!(least >= island::COLUMN_LEAST, "{percent}: {least:?}");
        }
    }

    #[test]
    fn under_that_the_overview_leaves_and_three_columns_stay() {
        for window in [1151., 1100., 1000.] {
            let lay = of_a_window(window);
            assert_eq!((lay.across, lay.overview), (3, None), "{window}");
            assert!(lay.widths[0] >= island::COLUMN_LEAST, "{window}");
        }
    }

    #[test]
    fn the_narrowest_window_has_two_columns_and_ready_goes_under_working() {
        for window in [999., 940., 880.] {
            let lay = of_a_window(window);
            assert_eq!((lay.across, lay.overview), (2, None), "{window}");
            assert_eq!(lay.gap, island::GAP_TIGHT, "{window}");
            assert_eq!(lay.width(Lane::Working), lay.width(Lane::Ready));
            assert!(lay.widths[0] * 2. + lay.gap <= lay.whole, "{window}");
        }
    }

    #[test]
    fn beside_the_list_of_sessions_the_same_rule_holds_for_the_room_that_is_left() {
        let beside = |window: f32| Lay::of(px(window - 264. - 12.), island::gap(px(window)));
        let wide = beside(1440.);
        assert_eq!(
            (wide.across, wide.overview),
            (3, Some(island::OVERVIEW_LEAST))
        );
        assert!(wide.widths[0] >= island::COLUMN_LEAST);
        assert_eq!(beside(1184.).across, 2);
        assert_eq!(beside(880.).across, 2);
        let least = Lay::of(px(500.), island::GAP_TIGHT);
        let hidden = Lay::lanes_alone(px(1424.), island::GAP);
        assert_eq!((hidden.across, hidden.overview), (3, None));
        let taken = hidden
            .widths
            .iter()
            .fold(island::GAP * 2., |sum, lane| sum + *lane);
        assert!(
            taken <= px(1424.) && taken > px(1421.),
            "they share the whole room"
        );
        let alone = Lay::alone(px(720.), island::GAP);
        assert_eq!(
            (alone.across, alone.overview, alone.whole),
            (1, None, px(720.))
        );
        assert_eq!((least.across, least.widths[0]), (1, px(500.)));
    }
}
