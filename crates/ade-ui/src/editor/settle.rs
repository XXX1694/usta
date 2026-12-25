use std::ops::Range;
use std::sync::Arc;

use ade_files::{Choice, Clash, Meeting, meet};

const MOST_COMPARED: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub place: Range<usize>,
    pub other: Arc<str>,
    pub there: Range<usize>,
    pub is_touched: bool,
    pub is_unfolded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Typed {
    pub from: usize,
    pub to: usize,
    pub now: usize,
    pub length_before: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    One(Range<usize>, Choice),
    All(Choice),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum After {
    Open {
        base: String,
        text: String,
        sites: Vec<Site>,
    },
    Closed(String),
}

pub fn sites_of(clash: &Clash) -> Vec<Site> {
    let site = |place: &ade_files::Place| Site {
        place: place.ours.clone(),
        other: clash.theirs()[place.theirs.clone()].into(),
        there: place.theirs.clone(),
        is_touched: false,
        is_unfolded: false,
    };
    clash.places().map(site).collect()
}

pub fn is_too_large(clash: &Clash) -> bool {
    clash.ours().len().max(clash.theirs().len()) > MOST_COMPARED
}

pub(super) fn touch(one: &Range<usize>, other: &Range<usize>) -> bool {
    one == other || (one.start < other.end && other.start < one.end)
}

fn closed(text: String, meeting: Meeting) -> After {
    let joined = match meeting {
        Meeting::Theirs(edits) | Meeting::Both(edits) => edits.apply(&text),
        Meeting::Same | Meeting::Clash(_) => None,
    };
    After::Closed(joined.unwrap_or(text))
}

pub fn met_again(base: &str, ours: &str, theirs: &str) -> After {
    match meet(base, ours, theirs) {
        Meeting::Clash(clash) => After::Open {
            base: base.to_owned(),
            text: ours.to_owned(),
            sites: sites_of(&clash),
        },
        other => closed(ours.to_owned(), other),
    }
}

pub fn settled(base: &str, ours: &str, theirs: &str, pick: &Pick) -> Option<After> {
    let clash = match meet(base, ours, theirs) {
        Meeting::Clash(clash) => clash,
        other => return Some(closed(ours.to_owned(), other)),
    };
    let (place, choice) = match pick {
        Pick::One(place, choice) => (place, *choice),
        Pick::All(choice) => {
            let every = vec![*choice; clash.places().count()];
            return clash.resolved(&every).map(After::Closed);
        }
    };
    let at = clash.places().position(|it| touch(&it.ours, place))?;
    let settled = clash.settle(at, choice)?;
    let text = settled.edits.apply(ours)?;
    Some(met_again(&settled.base, &text, theirs))
}

impl Site {
    pub fn moves(&mut self, typed: Typed) {
        let Range { start, end } = self.place;
        let Typed {
            from,
            to,
            now,
            length_before,
        } = typed;
        let shift = |place: usize| place - to + now;
        let is_after = from >= end && (from > end || end < length_before || start == end);
        let is_before = to <= start && (from < start || start == end);
        if is_before {
            self.place = shift(start)..shift(end);
        } else if !is_after {
            self.place = start.min(from)..shift(end.max(to));
            self.is_touched = true;
        }
    }

    pub fn holds(&self, cursor: usize) -> bool {
        self.place.contains(&cursor) || cursor == self.place.start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "a\nb\nc\nd\ne\n";
    const OURS: &str = "a\nmine\nc\nd\nMINE\n";
    const THEIRS: &str = "zero\na\nhis\nc\nd\nHIS\n";

    fn first() -> Pick {
        Pick::One(2..7, Choice::Theirs)
    }

    #[test]
    fn a_choice_settles_one_place_and_the_last_one_brings_the_rest() {
        let Some(After::Open { base, text, sites }) = settled(BASE, OURS, THEIRS, &first()) else {
            panic!("one place is left");
        };
        assert_eq!(text, "a\nhis\nc\nd\nMINE\n");
        assert_eq!(sites.len(), 1);
        assert_eq!(&*sites[0].other, "HIS\n");
        assert_eq!(&text[sites[0].place.clone()], "MINE\n");
        for (choice, wanted) in [
            (Choice::Ours, "zero\na\nhis\nc\nd\nMINE\n"),
            (Choice::Theirs, "zero\na\nhis\nc\nd\nHIS\n"),
            (Choice::Both, "zero\na\nhis\nc\nd\nMINE\nHIS\n"),
        ] {
            let pick = Pick::One(sites[0].place.clone(), choice);
            let after = settled(&base, &text, THEIRS, &pick);
            assert_eq!(after, Some(After::Closed(wanted.to_owned())), "{choice:?}");
        }
    }

    #[test]
    fn all_at_once_leaves_what_nobody_disputes() {
        for (choice, wanted) in [
            (Choice::Ours, "zero\na\nmine\nc\nd\nMINE\n"),
            (Choice::Theirs, THEIRS),
        ] {
            let after = settled(BASE, OURS, THEIRS, &Pick::All(choice));
            assert_eq!(after, Some(After::Closed(wanted.to_owned())), "{choice:?}");
        }
    }

    #[test]
    fn a_place_that_became_the_same_is_no_dispute() {
        let after = met_again(BASE, "a\nhis\nc\nd\ne\n", THEIRS);
        assert_eq!(after, After::Closed(THEIRS.to_owned()));
        let After::Open { sites, .. } = met_again(BASE, OURS, THEIRS) else {
            panic!("two places are disputed");
        };
        assert_eq!(sites.len(), 2);
    }

    #[test]
    fn a_place_moves_with_the_text_and_knows_when_it_is_touched() {
        let edit = |from: usize, to: usize, now: usize, length_before: usize| Typed {
            from,
            to,
            now,
            length_before,
        };
        for (what, edit, wanted, is_touched) in [
            ("above", edit(0, 0, 3, 40), 13..23, false),
            ("above, cut", edit(2, 6, 2, 40), 6..16, false),
            ("below", edit(20, 20, 25, 40), 10..20, false),
            ("inside", edit(12, 12, 13, 40), 10..21, true),
            ("at its beginning", edit(10, 10, 12, 40), 10..22, true),
            ("over its beginning", edit(8, 12, 8, 40), 8..16, true),
            ("over all of it", edit(5, 25, 6, 40), 5..6, true),
        ] {
            let mut site = Site {
                place: 10..20,
                other: "his\n".into(),
                there: 0..4,
                is_touched: false,
                is_unfolded: false,
            };
            site.moves(edit);
            assert_eq!(
                (site.place, site.is_touched),
                (wanted, is_touched),
                "{what}"
            );
        }
        let mut last = Site {
            place: 10..20,
            other: "his\n".into(),
            there: 0..4,
            is_touched: false,
            is_unfolded: false,
        };
        last.moves(edit(20, 20, 21, 20));
        assert_eq!(last.place, 10..21, "the last line goes on");
        let mut empty = Site {
            place: 10..10,
            other: "his\n".into(),
            there: 0..4,
            is_touched: false,
            is_unfolded: false,
        };
        empty.moves(edit(10, 10, 12, 40));
        assert_eq!((empty.place, empty.is_touched), (12..12, false));
    }
}
