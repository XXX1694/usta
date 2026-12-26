use std::collections::{HashMap, HashSet};
use std::path::Path;

use ade_core::{SessionId, time};
use chrono::{DateTime, TimeDelta, Utc};

use super::Sharing;

const GIT_MAY_BE_BEHIND: TimeDelta = TimeDelta::seconds(5);
const HEARD_LATE: TimeDelta = TimeDelta::seconds(60);

struct Edit {
    made_at: DateTime<Utc>,
    is_from_before: bool,
    has_landed: bool,
}

#[derive(Default)]
pub(super) struct Edits {
    files: HashMap<String, Edit>,
    last_turn: u64,
}

impl Edit {
    fn is_since(&self, committed: i64) -> bool {
        self.made_at.timestamp() > committed
    }
}

impl Edits {
    fn note(&mut self, path: &str, at: DateTime<Utc>) -> bool {
        let new = Edit {
            made_at: at,
            is_from_before: time::now() - at > HEARD_LATE,
            has_landed: false,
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

    fn since(&self, committed: i64) -> impl Iterator<Item = &str> {
        let later = self.files.iter();
        let later = later.filter(move |(_, edit)| edit.is_since(committed));
        later.map(|(path, _)| path.as_str())
    }
}

impl Sharing {
    pub(super) fn note_an_edit(&mut self, id: SessionId, path: &str, at: DateTime<Utc>) {
        if self.edits.entry(id).or_default().note(path, at) {
            self.has_turned(id);
        }
    }

    fn has_turned(&mut self, id: SessionId) {
        self.turns += 1;
        self.edits.entry(id).or_default().last_turn = self.turns;
    }

    pub(in crate::cockpit) fn last_turn_of(&self, id: SessionId) -> Option<u64> {
        self.edits.get(&id).map(|edits| edits.last_turn)
    }

    pub(in crate::cockpit) fn has_edited(&self, id: SessionId, path: &Path) -> bool {
        let edits = self.edits.get(&id);
        edits.is_some_and(|edits| {
            path.to_str()
                .is_some_and(|path| edits.files.contains_key(path))
        })
    }

    pub(in crate::cockpit) fn has_loose_edits(&self, id: SessionId) -> Option<bool> {
        let edits = self.edits.get(&id)?;
        Some(edits.loose().next().is_some())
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

    pub(super) fn land(&mut self, here: &[SessionId], committed: Option<i64>, dirty: &[&str]) {
        let committed = committed.unwrap_or(i64::MIN);
        let known = || here.iter().filter_map(|id| self.edits.get(id));
        let later: HashSet<String> = known()
            .flat_map(|edits| edits.since(committed))
            .map(str::to_owned)
            .collect();
        let settled = time::now() - GIT_MAY_BE_BEHIND;
        let mut turned = Vec::new();
        for id in here {
            let Some(edits) = self.edits.get_mut(id) else {
                continue;
            };
            let loose = edits.files.iter_mut().filter(|(_, edit)| !edit.has_landed);
            for (path, edit) in loose {
                let is_dirty = dirty.iter().any(|file| Path::new(path).ends_with(file));
                let was_committed = !edit.is_since(committed);
                edit.has_landed = match is_dirty {
                    true => edit.is_from_before && was_committed && later.contains(path),
                    false => was_committed || edit.made_at < settled,
                };
                if edit.has_landed {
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
    use super::*;

    const FILE: &str = "/work/harbor/src/menu.js";

    fn at(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000 + seconds, 0).unwrap()
    }

    impl Sharing {
        fn sees(&mut self, here: &[SessionId], committed: i64, dirty: &[&str]) {
            self.land(here, Some(at(committed).timestamp()), dirty);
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
