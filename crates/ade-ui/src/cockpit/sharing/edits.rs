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
    loose_since: DateTime<Utc>,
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
            let since = self.loose_since;
            let left_nothing = seen.is_some_and(|seen| seen.went_nowhere(looked, since));
            self.was_taken_back = went && left_nothing && rests;
        }
        self.has_landed != had_landed
    }

    fn lies_somewhere_since(&self) -> Option<DateTime<Utc>> {
        let went_elsewhere = self.went_at.is_some() && !self.was_taken_back;
        (!self.has_landed || went_elsewhere).then_some(self.loose_since)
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
            loose_since: at,
            is_from_before: time::now() - at > HEARD_LATE,
            has_landed: false,
            went_at: None,
            seen: None,
            was_taken_back: false,
        };
        match self.files.get_mut(path) {
            Some(known) if at <= known.made_at => false,
            Some(known) => {
                let before = std::mem::replace(known, new);
                known.loose_since = before.lies_somewhere_since().unwrap_or(at);
                before.has_landed
            }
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
mod tests;
