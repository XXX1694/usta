use std::collections::HashSet;
use std::path::Path;

use ade_core::SessionId;
use ade_git::{ChangeKind, Elsewhere};
use chrono::{DateTime, Utc};

use crate::cockpit::GitView;

#[derive(Clone, Copy)]
pub(in crate::cockpit) struct Looked<'a> {
    pub(in crate::cockpit) roots: [&'a Path; 2],
    pub(in crate::cockpit) dirty: &'a [&'a str],
    pub(in crate::cockpit) new: &'a [&'a str],
    pub(in crate::cockpit) elsewhere: &'a Elsewhere,
    pub(in crate::cockpit) committed: Option<i64>,
    pub(in crate::cockpit) at_work: &'a [SessionId],
    pub(in crate::cockpit) gone_from_disk: &'a HashSet<String>,
    pub(in crate::cockpit) a_path_appeared: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::cockpit) struct Seen {
    path: String,
    is_new: bool,
    beside: Elsewhere,
}

#[derive(Default)]
pub(in crate::cockpit) struct Shown<'a> {
    pub(in crate::cockpit) dirty: Vec<&'a str>,
    pub(in crate::cockpit) new: Vec<&'a str>,
}

impl<'a> Shown<'a> {
    pub(in crate::cockpit) fn by(view: &'a GitView) -> Self {
        let dirty = view.files.iter();
        let new = dirty
            .clone()
            .filter(|file| file.kind == ChangeKind::Untracked);
        Self {
            dirty: dirty.map(|file| file.path.as_str()).collect(),
            new: new.map(|file| file.path.as_str()).collect(),
        }
    }

    pub(in crate::cockpit) fn looked(
        &'a self,
        root: &'a Path,
        view: &'a GitView,
        at_work: &'a [SessionId],
        gone_from_disk: &'a HashSet<String>,
        a_path_appeared: bool,
    ) -> Looked<'a> {
        Looked {
            roots: [root, &view.snapshot.root],
            dirty: &self.dirty,
            new: &self.new,
            elsewhere: &view.snapshot.elsewhere,
            committed: view.snapshot.committed_at,
            at_work,
            gone_from_disk,
            a_path_appeared,
        }
    }
}

impl Looked<'_> {
    pub(in crate::cockpit) fn sees(&self, edited: &str) -> Option<Seen> {
        let edited = Path::new(edited);
        let inside = |root: &&Path| edited.strip_prefix(root).ok();
        let inside = self.roots.iter().find_map(inside).unwrap_or(edited);
        let is_among = |files: &[&str]| files.iter().any(|file| inside == Path::new(file));
        is_among(self.dirty).then(|| Seen {
            path: inside.to_string_lossy().into_owned(),
            is_new: is_among(self.new),
            beside: self.elsewhere.clone(),
        })
    }
}

impl Seen {
    pub(super) fn new_path(&self) -> Option<&str> {
        self.is_new.then_some(self.path.as_str())
    }

    pub(super) fn went_nowhere(&self, looked: &Looked<'_>, since: DateTime<Utc>) -> bool {
        let beside = looked.elsewhere;
        let lies_in_the_stash = beside.holds_since(&self.path, since.timestamp());
        if lies_in_the_stash || !beside.took_nothing_since(&self.beside) {
            return false;
        }
        if !self.is_new {
            return true;
        }
        looked.gone_from_disk.contains(&self.path) && !looked.a_path_appeared
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/work/harbor";

    fn beside(stash: Option<&str>, head_went: Option<&str>) -> Elsewhere {
        Elsewhere {
            stash: stash.map(str::to_owned),
            head_went: head_went.map(str::to_owned),
            ..Elsewhere::default()
        }
    }

    fn looked<'a>(
        dirty: &'a [&'a str],
        new: &'a [&'a str],
        elsewhere: &'a Elsewhere,
        gone: &'a HashSet<String>,
        a_path_appeared: bool,
    ) -> Looked<'a> {
        Looked {
            roots: [Path::new(ROOT); 2],
            dirty,
            new,
            elsewhere,
            committed: None,
            at_work: &[],
            gone_from_disk: gone,
            a_path_appeared,
        }
    }

    fn seen(
        dirty: &[&str],
        new: &[&str],
        elsewhere: &Elsewhere,
        gone: &HashSet<String>,
        a_path_appeared: bool,
    ) -> Option<Seen> {
        looked(dirty, new, elsewhere, gone, a_path_appeared).sees("/work/harbor/src/menu.js")
    }

    #[test]
    fn an_edit_went_nowhere_only_when_nothing_could_have_taken_it() {
        let quiet = beside(None, Some("a b 10"));
        let none = HashSet::new();
        let edit = seen(&["src/menu.js"], &[], &quiet, &none, false).unwrap();
        let at_rest = looked(&[], &[], &quiet, &none, false);
        assert!(
            edit.went_nowhere(&at_rest, DateTime::UNIX_EPOCH),
            "it was thrown away"
        );
        let stashed = beside(Some("c"), Some("a b 10"));
        let with_stash = looked(&[], &[], &stashed, &none, false);
        assert!(
            !edit.went_nowhere(&with_stash, DateTime::UNIX_EPOCH),
            "a stash was made meanwhile"
        );
        let travelled = beside(None, Some("d a 20"));
        let after_travel = looked(&[], &[], &travelled, &none, false);
        assert!(
            !edit.went_nowhere(&after_travel, DateTime::UNIX_EPOCH),
            "HEAD was somewhere else"
        );

        let unwritten = beside(None, None);
        let blind = seen(&["src/menu.js"], &[], &unwritten, &none, false).unwrap();
        let still_blind = looked(&[], &[], &unwritten, &none, false);
        assert!(
            !blind.went_nowhere(&still_blind, DateTime::UNIX_EPOCH),
            "where HEAD went is unknown"
        );

        let new = seen(&["src/menu.js"], &["src/menu.js"], &quiet, &none, false).unwrap();
        assert!(
            !new.went_nowhere(&at_rest, DateTime::UNIX_EPOCH),
            "a new file may only be hidden while it still lies there"
        );
        let gone = HashSet::from(["src/menu.js".to_owned()]);
        let deleted = looked(&[], &[], &quiet, &gone, false);
        assert!(
            new.went_nowhere(&deleted, DateTime::UNIX_EPOCH),
            "a new file that left the disk was thrown away"
        );
        let renamed = looked(
            &["notes/latte.md"],
            &["notes/latte.md"],
            &quiet,
            &gone,
            true,
        );
        assert!(
            !new.went_nowhere(&renamed, DateTime::UNIX_EPOCH),
            "a path that appeared may hold the work under another name"
        );
        assert_eq!(
            seen(&["src/menu.js"], &["src/other.js"], &quiet, &none, false),
            Some(edit)
        );
    }
}
