use super::super::scale::Lanes;
use crate::tokens::{score, team};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WordsAt {
    pub(super) left: f32,
    pub(super) wide: f32,
    pub(super) is_in_the_bar: bool,
}

pub(super) fn words_at(
    long: f32,
    (from, to): (f32, f32),
    lanes: Lanes,
    is_at_work: bool,
) -> Option<WordsAt> {
    let inside = WordsAt {
        left: from + score::PAD,
        wide: to - from - score::PAD * 2.0,
        is_in_the_bar: true,
    };
    if long <= inside.wide {
        return Some(inside);
    }
    let room_after = match is_at_work {
        true => 0.0,
        false => lanes.right - team::AIR - (to + score::PAD),
    };
    let room_before = from - score::PAD - lanes.left;
    let after = |wide: f32| WordsAt {
        left: to + score::PAD,
        wide,
        is_in_the_bar: false,
    };
    let before = |wide: f32| WordsAt {
        left: from - score::PAD - wide,
        wide,
        is_in_the_bar: false,
    };
    if long <= room_after {
        return Some(after(long));
    }
    if long <= room_before {
        return Some(before(long));
    }
    let widest = [
        inside,
        after(room_after.min(long)),
        before(room_before.min(long)),
    ];
    let widest = widest.into_iter().max_by(|a, b| a.wide.total_cmp(&b.wide));
    widest.filter(|at| at.wide >= score::LEAST_WORDS)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANES: Lanes = Lanes {
        left: 144.0,
        right: 944.0,
    };

    fn left(long: f32, bar: (f32, f32), is_at_work: bool) -> Option<(f32, bool)> {
        let at = words_at(long, bar, LANES, is_at_work)?;
        Some((at.left, at.is_in_the_bar))
    }

    #[test]
    fn a_task_stands_in_its_bar_or_beside_it() {
        assert_eq!(left(100.0, (200.0, 400.0), true), Some((210.0, true)));
        let short = (400.0, 440.0);
        assert_eq!(left(100.0, short, false), Some((450.0, false)));
        let begun = (900.0, 944.0);
        assert_eq!(left(100.0, begun, true), Some((790.0, false)));
        let ended = (880.0, 920.0);
        assert_eq!(left(100.0, ended, false), Some((770.0, false)), "no room");
    }

    #[test]
    fn a_task_that_fits_nowhere_is_cut_where_the_room_is_widest() {
        let at = words_at(900.0, (200.0, 700.0), LANES, true).unwrap();
        assert_eq!((at.left, at.wide, at.is_in_the_bar), (210.0, 480.0, true));
        let narrow = Lanes {
            left: 144.0,
            right: 200.0,
        };
        assert_eq!(words_at(100.0, (150.0, 190.0), narrow, true), None);
    }
}
