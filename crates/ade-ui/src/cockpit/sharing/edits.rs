use std::collections::{HashMap, HashSet};
use std::path::Path;

use ade_core::{SessionId, time};
use chrono::{DateTime, TimeDelta, Utc};

use super::Sharing;
use super::looked::{Looked, Seen};

const GIT_MAY_BE_BEHIND: TimeDelta = TimeDelta::seconds(5);
const HEARD_LATE: TimeDelta = TimeDelta::seconds(60);

struct Edit {
    made_at: DateTime<Utc>,
    is_from_before: bool,
    has_landed: bool,
    went_at: Option<DateTime<Utc>>,
    seen: Option<Seen>,
    was_taken_back: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::cockpit) enum Stands {
    Landed,
    Loose,
}

#[derive(Default)]
pub(super) struct Edits {
    files: HashMap<String, Edit>,
    last_turn: u64,
}

fn is_since(at: DateTime<Utc>, committed: i64) -> bool {
    at.timestamp() > committed
}

impl Edit {
    fn has_turned(
        &mut self,
        (seen, rests): (Option<Seen>, bool),
        looked: &Looked<'_>,
        last: DateTime<Utc>,
    ) -> bool {
        let now = time::now();
        let committed = looked.committed.unwrap_or(i64::MIN);
        let had_landed = self.has_landed;
        let was_committed = !is_since(self.made_at, committed);
        if let Some(seen) = seen {
            let is_anothers = self.is_from_before && was_committed && is_since(last, committed);
            self.has_landed = match self.went_at {
                Some(went) => last > went,
                None => had_landed || is_anothers,
            };
            self.is_seen(seen);
        } else if !had_landed {
            self.has_landed = was_committed || self.made_at < now - GIT_MAY_BE_BEHIND;
            let went = self.has_landed && !was_committed;
            self.went_at = went.then_some(now);
            let seen = self.seen.as_ref();
            let left_nothing = seen.is_some_and(|seen| seen.went_nowhere(looked));
            let may_be_stashed = looked.elsewhere.has_a_stash_since(self.made_at.timestamp());
            self.was_taken_back = went && left_nothing && !may_be_stashed && rests;
        }
        self.has_landed != had_landed
    }

    fn is_seen(&mut self, seen: Seen) {
        if !self.has_landed {
            self.seen = Some(seen);
        }
    }
}

impl Edits {
    fn note(&mut self, path: &str, at: DateTime<Utc>) -> bool {
        let new = Edit {
            made_at: at,
            is_from_before: time::now() - at > HEARD_LATE,
            has_landed: false,
            went_at: None,
            seen: None,
            was_taken_back: false,
        };
        match self.files.get_mut(path) {
            Some(known) if at <= known.made_at => false,
            Some(known) => std::mem::replace(known, new).has_landed,
            None => self.files.insert(path.to_owned(), new).is_none(),
        }
    }

    fn loose(&self) -> impl Iterator<Item = &str> {
        let loose = self.files.iter().filter(|(_, edit)| !edit.has_landed);
        loose.map(|(path, _)| path.as_str())
    }

    fn new_paths_still_open(&self) -> impl Iterator<Item = &str> {
        self.files
            .values()
            .filter(|edit| !edit.has_landed)
            .filter_map(|edit| edit.seen.as_ref())
            .filter_map(Seen::new_path)
    }
}

impl Sharing {
    pub(super) fn note_an_edit(&mut self, id: SessionId, path: &str, at: DateTime<Utc>) {
        if self.edits.entry(id).or_default().note(path, at) {
            self.has_turned(id);
        }
    }

    pub(super) fn was_seen_changed(&mut self, id: SessionId, path: &str, seen: Seen) {
        let edits = self.edits.get_mut(&id);
        if let Some(edit) = edits.and_then(|edits| edits.files.get_mut(path)) {
            edit.is_seen(seen);
        }
    }

    fn has_turned(&mut self, id: SessionId) {
        self.turns += 1;
        self.edits.entry(id).or_default().last_turn = self.turns;
    }

    pub(in crate::cockpit) fn last_turn_of(&self, id: SessionId) -> Option<u64> {
        self.edits.get(&id).map(|edits| edits.last_turn)
    }

    pub(in crate::cockpit) fn edited(
        &self,
        id: SessionId,
        path: &Path,
    ) -> Option<(Stands, DateTime<Utc>)> {
        let edit = self.edits.get(&id)?.files.get(path.to_str()?)?;
        let stands = match edit.has_landed {
            true => Stands::Landed,
            false => Stands::Loose,
        };
        Some((stands, edit.made_at))
    }

    pub(in crate::cockpit) fn took_every_edit_back(&self, id: SessionId) -> bool {
        let edits = self.edits.get(&id).map(|edits| &edits.files);
        let went = |edit: &Edit| edit.has_landed && edit.was_taken_back;
        edits.is_some_and(|files| !files.is_empty() && files.values().all(went))
    }

    pub(in crate::cockpit) fn has_loose_edits(&self, id: SessionId) -> Option<bool> {
        let edits = self.edits.get(&id)?;
        Some(edits.loose().next().is_some())
    }

    pub(in crate::cockpit) fn new_files_still_open(&self, here: &[SessionId]) -> HashSet<String> {
        here.iter()
            .filter_map(|id| self.edits.get(id))
            .flat_map(Edits::new_paths_still_open)
            .map(str::to_owned)
            .collect()
    }

    pub(in crate::cockpit) fn edited_by_both(
        &self,
        one: SessionId,
        other: SessionId,
    ) -> impl Iterator<Item = &str> {
        let both = self.edits.get(&one).zip(self.edits.get(&other));
        both.into_iter().flat_map(|(one, other)| {
            let theirs: HashSet<&str> = other.loose().collect();
            one.loose().filter(move |path| theirs.contains(path))
        })
    }

    pub(super) fn land(&mut self, here: &[SessionId], looked: Looked<'_>) {
        let mut last: HashMap<String, DateTime<Utc>> = HashMap::new();
        let known = here.iter().filter_map(|id| self.edits.get(id));
        for (path, edit) in known.flat_map(|edits| &edits.files) {
            let last = last.entry(path.clone()).or_insert(edit.made_at);
            *last = edit.made_at.max(*last);
        }
        let mut turned = Vec::new();
        for id in here {
            let edits = self.edits.get_mut(id);
            for (path, edit) in edits.into_iter().flat_map(|edits| &mut edits.files) {
                let seen = looked.sees(path);
                let last = last.get(path).copied().unwrap_or(edit.made_at);
                let rests = !looked.at_work.contains(id);
                if edit.has_turned((seen, rests), &looked, last) {
                    turned.push(*id);
                }
            }
        }
        turned.dedup();
        for id in turned {
            self.has_turned(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use ade_git::Elsewhere;

    use super::*;

    const ROOT: &str = "/work/harbor";
    const FILE: &str = "/work/harbor/src/menu.js";

    fn at(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000 + seconds, 0).unwrap()
    }

    impl Sharing {
        fn looks(&mut self, (here, at_work): (&[SessionId], &[SessionId]), dirty: &[&str]) {
            self.looks_after(here, at_work, 0, dirty);
        }

        fn looks_after(
            &mut self,
            here: &[SessionId],
            at_work: &[SessionId],
            committed: i64,
            dirty: &[&str],
        ) {
            let elsewhere = Elsewhere {
                head_went: Some("the commit before".to_owned()),
                ..Elsewhere::default()
            };
            let gone = HashSet::new();
            let looked = Looked {
                roots: [Path::new(ROOT); 2],
                dirty,
                new: &[],
                elsewhere: &elsewhere,
                committed: Some(at(committed).timestamp()),
                at_work,
                gone_from_disk: &gone,
                a_path_appeared: false,
            };
            self.land(here, looked);
        }

        fn sees(&mut self, here: &[SessionId], committed: i64, dirty: &[&str]) {
            self.looks_after(here, &[], committed, dirty);
        }
    }

    #[test]
    fn a_change_is_somebodys_until_it_is_committed() {
        time::hold(at(10));
        let (raf, latte) = (SessionId::new(), SessionId::new());
        let mut sharing = Sharing::default();
        assert_eq!(sharing.has_loose_edits(raf), None);
        sharing.note_an_edit(raf, FILE, at(10));
        sharing.sees(&[raf, latte], 0, &["src/menu.js"]);
        assert_eq!(sharing.has_loose_edits(raf), Some(true));

        time::hold(at(40));
        sharing.sees(&[raf, latte], 30, &[]);
        assert_eq!(sharing.has_loose_edits(raf), Some(false));
        sharing.note_an_edit(latte, FILE, at(40));
        sharing.sees(&[raf, latte], 30, &["src/menu.js"]);
        assert_eq!(sharing.has_loose_edits(raf), Some(false), "it is done");
        assert_eq!(sharing.has_loose_edits(latte), Some(true));
        assert_eq!(sharing.edited_by_both(raf, latte).count(), 0);

        sharing.note_an_edit(raf, FILE, at(50));
        assert_eq!(sharing.edited_by_both(raf, latte).count(), 1, "both now");
    }

    #[test]
    fn a_fresh_change_git_has_not_seen_yet_stays() {
        time::hold(at(10));
        let id = SessionId::new();
        let mut sharing = Sharing::default();
        sharing.note_an_edit(id, FILE, at(9));
        sharing.sees(&[id], 0, &[]);
        assert_eq!(sharing.has_loose_edits(id), Some(true));
        time::hold(at(60));
        sharing.sees(&[id], 0, &[]);
        assert_eq!(sharing.has_loose_edits(id), Some(false), "it was undone");
    }

    #[test]
    fn a_change_put_aside_and_taken_back_is_somebodys_again() {
        time::hold(at(10));
        let id = SessionId::new();
        let mut sharing = Sharing::default();
        sharing.note_an_edit(id, FILE, at(10));
        sharing.sees(&[id], 0, &["src/menu.js"]);
        time::hold(at(20));
        sharing.sees(&[id], 0, &[]);
        assert_eq!(sharing.has_loose_edits(id), Some(false), "it is put aside");
        time::hold(at(30));
        sharing.sees(&[id], 25, &["src/menu.js"]);
        assert_eq!(sharing.has_loose_edits(id), Some(true), "it is back");

        time::hold(at(40));
        sharing.sees(&[id], 35, &[]);
        assert_eq!(sharing.has_loose_edits(id), Some(false), "it is committed");
        time::hold(at(50));
        sharing.sees(&[id], 35, &["src/menu.js"]);
        assert_eq!(
            sharing.has_loose_edits(id),
            Some(false),
            "it is not its own"
        );
    }

    #[test]
    fn only_a_change_that_was_seen_and_went_while_its_session_rested_is_taken_back() {
        time::hold(at(10));
        let [undone, hidden, put_aside] = [(); 3].map(|()| SessionId::new());
        let all = [undone, hidden, put_aside];
        let mut sharing = Sharing::default();
        for id in all {
            sharing.note_an_edit(id, FILE, at(10));
            assert!(!sharing.took_every_edit_back(id), "it is there");
        }
        let (both, alone) = ([undone, put_aside], [put_aside]);
        sharing.looks((&both, &alone), &["src/menu.js"]);
        sharing.looks((&[hidden], &[]), &[]);
        time::hold(at(60));
        sharing.looks((&[hidden], &[]), &[]);
        sharing.looks((&both, &alone), &[]);
        assert!(sharing.took_every_edit_back(undone));
        assert!(
            !sharing.took_every_edit_back(hidden),
            "git never showed this file: it may lie there still"
        );
        assert!(
            !sharing.took_every_edit_back(put_aside),
            "the agent put it aside itself, in the middle of its work"
        );

        time::hold(at(70));
        sharing.looks((&[undone], &[]), &["src/menu.js"]);
        assert!(!sharing.took_every_edit_back(undone), "it is back");
    }

    #[test]
    fn a_file_is_the_one_git_shows_only_by_its_whole_path() {
        let gone = HashSet::new();
        let looked = Looked {
            roots: [Path::new(ROOT), Path::new("/real/harbor")],
            dirty: &["src/menu.js"],
            new: &[],
            elsewhere: &Elsewhere::default(),
            committed: None,
            at_work: &[],
            gone_from_disk: &gone,
            a_path_appeared: false,
        };
        for shown in [FILE, "/real/harbor/src/menu.js", "src/menu.js"] {
            assert!(looked.sees(shown).is_some(), "{shown}");
        }
        for another in [
            "/work/harbor/cache/src/menu.js",
            "/work/another/src/menu.js",
            "cache/src/menu.js",
            "/work/harbor/src/menu.json",
        ] {
            assert!(looked.sees(another).is_none(), "{another}");
        }
    }

    #[test]
    fn a_change_thrown_away_does_not_come_back_with_the_next_one() {
        time::hold(at(10));
        let (raf, latte) = (SessionId::new(), SessionId::new());
        let mut sharing = Sharing::default();
        sharing.note_an_edit(raf, FILE, at(10));
        sharing.sees(&[raf, latte], 0, &["src/menu.js"]);
        time::hold(at(20));
        sharing.sees(&[raf, latte], 0, &[]);
        time::hold(at(30));
        sharing.note_an_edit(latte, FILE, at(30));
        sharing.sees(&[raf, latte], 0, &["src/menu.js"]);
        assert_eq!(sharing.has_loose_edits(raf), Some(false));
        assert_eq!(sharing.has_loose_edits(latte), Some(true));
        assert_eq!(sharing.edited_by_both(raf, latte).count(), 0);
    }

    #[test]
    fn after_a_restart_the_last_commit_tells_whose_change_is_left() {
        time::hold(at(1_000));
        let (raf, latte) = (SessionId::new(), SessionId::new());
        let mut sharing = Sharing::default();
        sharing.note_an_edit(raf, FILE, at(10));
        sharing.sees(&[raf, latte], 30, &["src/menu.js"]);
        assert_eq!(sharing.has_loose_edits(raf), Some(true), "it was left out");
        sharing.note_an_edit(latte, FILE, at(40));
        sharing.sees(&[raf, latte], 30, &["src/menu.js"]);
        assert_eq!(sharing.has_loose_edits(raf), Some(false));
        assert_eq!(sharing.has_loose_edits(latte), Some(true));
    }
}
