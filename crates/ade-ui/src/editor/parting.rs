use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use ade_files::{Basis, Meeting, Opened, meet};
use gpui_kit::component::diff::DiffFile;

use super::settle::{Site, touch};

const A_MARK: &str = "<<<<<<< ";
const NOBODY_KNOWS: &str = "\u{e000}\n";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parting {
    pub name: Arc<str>,
    pub base: Arc<str>,
    pub ours: Arc<str>,
    pub theirs: Arc<str>,
    pub places: Vec<Pair>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub ours: Range<usize>,
    pub theirs: Range<usize>,
}

pub(super) enum Road {
    Nearer { from: Basis, mine: Opened },
    Here(Basis),
}

impl Parting {
    fn of(text: &str) -> Option<Self> {
        if !text.contains(A_MARK) {
            return None;
        }
        let file = DiffFile::parse_conflicts("", text).ok()?;
        let conflicts = file.conflicts();
        let name = conflicts.first()?.incoming_label().to_string();
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let told = |lines_of: Range<usize>| {
            let lines = lines.get(lines_of.start - 1..lines_of.end - 1);
            lines.unwrap_or_default().concat()
        };
        let (mut base, mut ours, mut theirs) = (String::new(), String::new(), String::new());
        let mut next = 1;
        for conflict in conflicts {
            let agreed = told(next..conflict.lines().start);
            for side in [&mut base, &mut ours, &mut theirs] {
                side.push_str(&agreed);
            }
            let (mine, his) = (
                told(conflict.current_lines()),
                told(conflict.incoming_lines()),
            );
            let before = conflict.base_lines().map(told);
            let before = before.filter(|before| *before != mine && *before != his);
            base.push_str(before.as_deref().unwrap_or(NOBODY_KNOWS));
            ours.push_str(&mine);
            theirs.push_str(&his);
            next = conflict.lines().end;
        }
        let agreed = told(next..lines.len() + 1);
        for side in [&mut base, &mut ours, &mut theirs] {
            side.push_str(&agreed);
        }
        let Meeting::Clash(clash) = meet(&base, &ours, &theirs) else {
            return None;
        };
        let pair = |place: &ade_files::Place| Pair {
            ours: place.ours.clone(),
            theirs: place.theirs.clone(),
        };
        Some(Self {
            places: clash.places().map(pair).collect(),
            name: name.into(),
            base: base.into(),
            ours: ours.into(),
            theirs: theirs.into(),
        })
    }

    pub(super) fn in_the_file(path: &Path, opened: &Opened) -> Option<Self> {
        let parting = Self::of(&opened.text)?;
        ade_git::is_parted(path).then_some(parting)
    }

    pub(super) fn mine_in(path: &Path, opened: Opened) -> Opened {
        match Self::in_the_file(path, &opened) {
            Some(parting) => parting.mine(&opened),
            None => opened,
        }
    }

    pub(super) fn basis(&self, opened: &Opened) -> Basis {
        Basis::before_a_merge(opened, Arc::clone(&self.base))
    }

    fn mine(&self, opened: &Opened) -> Opened {
        Opened {
            text: Arc::clone(&self.ours),
            stamp: Basis::before_a_merge(opened, Arc::clone(&self.ours)).stamp,
            ..opened.clone()
        }
    }

    pub(super) fn road(
        &self,
        known: Option<&Self>,
        (ours, basis): (&str, &Basis),
        opened: &Opened,
    ) -> Road {
        let begins = self.basis(opened);
        if *basis.text == *self.ours {
            return Road::Here(begins);
        }
        let changed = known.filter(|known| *known != self);
        let untouched = changed.filter(|known| *known.ours == *ours && *known.base == *basis.text);
        if let Some(known) = untouched {
            return Road::Nearer {
                from: Basis::before_a_merge(opened, Arc::clone(&known.ours)),
                mine: self.mine(opened),
            };
        }
        if known.is_some() || basis.stamp.same_text(&begins.stamp) {
            let mut basis = basis.clone();
            basis.stamp = begins.stamp;
            return Road::Here(basis);
        }
        Road::Nearer {
            from: basis.clone(),
            mine: self.mine(opened),
        }
    }

    pub(super) fn at(&self, site: &Site) -> Option<usize> {
        let mut places = self.places.iter();
        places.position(|place| touch(&place.theirs, &site.there))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "one\n<<<<<<< HEAD\nTWO\n||||||| 1f2e3d4\ntwo\n=======\n2\n>>>>>>> main\nthree\n\
                        <<<<<<< HEAD\n||||||| 1f2e3d4\nsix\n=======\n6\n>>>>>>> main\nseven\n";

    #[test]
    fn three_texts_are_read_out_of_the_marks_of_git() {
        let parting = Parting::of(FILE).unwrap();
        assert_eq!(&*parting.name, "main");
        assert_eq!(&*parting.base, "one\ntwo\nthree\nsix\nseven\n");
        assert_eq!(&*parting.ours, "one\nTWO\nthree\nseven\n");
        assert_eq!(&*parting.theirs, "one\n2\nthree\n6\nseven\n");
        let places: Vec<(&str, &str)> = parting
            .places
            .iter()
            .map(|pair| {
                (
                    &parting.ours[pair.ours.clone()],
                    &parting.theirs[pair.theirs.clone()],
                )
            })
            .collect();
        assert_eq!(places, [("TWO\n", "2\n"), ("", "6\n")]);
    }

    #[test]
    fn a_merge_that_keeps_no_base_is_read_too() {
        let file = "<<<<<<< HEAD\nmine\n=======\nhis\n>>>>>>> origin/main\n";
        let parting = Parting::of(file).unwrap();
        assert_eq!(&*parting.name, "origin/main");
        assert_eq!((&*parting.ours, &*parting.theirs), ("mine\n", "his\n"));
        assert_eq!((parting.places.len(), &*parting.base), (1, NOBODY_KNOWS));
    }

    #[test]
    fn lines_that_one_side_has_deleted_are_asked_about_too() {
        for before in ["", "||||||| 1f2e3d4\n"] {
            let file = format!(
                "<<<<<<< HEAD\n{before}=======\nhis\n>>>>>>> main\nagreed\n\
                 <<<<<<< HEAD\nmine\n{before}=======\n>>>>>>> main\n"
            );
            let parting = Parting::of(&file).unwrap();
            assert_eq!(parting.places.len(), 2, "{file}");
            assert_eq!(&*parting.ours, "agreed\nmine\n");
            assert_eq!(&*parting.theirs, "his\nagreed\n");
        }
    }

    #[test]
    fn marks_that_are_only_words_part_nothing() {
        for text in [
            "a plain text\n",
            "to begin: <<<<<<< HEAD\n",
            "<<<<<<< HEAD\nnever ends\n",
            "<<<<<<< HEAD\nthe same\n=======\nthe same\n>>>>>>> main\n",
        ] {
            assert_eq!(Parting::of(text), None, "{text:?}");
        }
    }

    fn found(text: &str) -> Opened {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("cart.rs");
        std::fs::write(&file, text).unwrap();
        match ade_files::open(&file) {
            Ok(ade_files::Found::Text(opened)) => opened,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_text_older_than_the_conflict_first_takes_in_what_git_joined() {
        let marked = found(FILE);
        let parting = Parting::of(FILE).unwrap();
        let older = "zero\nTWO\nthree\nseven\n";
        let road = parting.road(None, (older, &Basis::found(&found(older))), &marked);
        let Road::Nearer { from, mine } = road else {
            panic!("it does not stand in the conflict yet");
        };
        assert_eq!((&*from.text, &*mine.text), (older, &*parting.ours));
        let road = parting.road(None, (&mine.text, &Basis::found(&mine)), &marked);
        let Road::Here(basis) = road else {
            panic!("it stands in the conflict now");
        };
        assert_eq!(basis.text, parting.base);
        let mut chosen = basis;
        chosen.text = parting.theirs.clone();
        let road = parting.road(None, (&parting.ours, &chosen), &marked);
        let is_kept = matches!(road, Road::Here(basis) if basis.text == parting.theirs);
        assert!(is_kept, "what was chosen before a restart stays");
    }

    #[test]
    fn a_place_that_is_left_is_known_among_all_of_them() {
        let parting = Parting::of(FILE).unwrap();
        let site = |there: Range<usize>| Site {
            place: 0..0,
            other: "".into(),
            there,
            is_touched: false,
            is_unfolded: false,
        };
        assert_eq!(parting.at(&site(4..6)), Some(0));
        assert_eq!(parting.at(&site(12..14)), Some(1));
        assert_eq!(parting.at(&site(0..2)), None);
    }
}
