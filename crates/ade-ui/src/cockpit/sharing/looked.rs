use std::path::Path;

use ade_core::SessionId;
use ade_git::{ChangeKind, Elsewhere};

use crate::cockpit::GitView;

#[derive(Clone, Copy)]
pub(in crate::cockpit) struct Looked<'a> {
    pub(in crate::cockpit) roots: [&'a Path; 2],
    pub(in crate::cockpit) dirty: &'a [&'a str],
    pub(in crate::cockpit) new: &'a [&'a str],
    pub(in crate::cockpit) elsewhere: &'a Elsewhere,
    pub(in crate::cockpit) committed: Option<i64>,
    pub(in crate::cockpit) at_work: &'a [SessionId],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::cockpit) struct Seen {
    is_new: bool,
    beside: Elsewhere,
}

#[derive(Default)]
pub(in crate::cockpit) struct Shown<'a> {
    dirty: Vec<&'a str>,
    new: Vec<&'a str>,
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
    ) -> Looked<'a> {
        Looked {
            roots: [root, &view.snapshot.root],
            dirty: &self.dirty,
            new: &self.new,
            elsewhere: &view.snapshot.elsewhere,
            committed: view.snapshot.committed_at,
            at_work,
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
            is_new: is_among(self.new),
            beside: self.elsewhere.clone(),
        })
    }
}

impl Seen {
    pub(super) fn went_nowhere(&self, now: &Elsewhere) -> bool {
        !self.is_new && now.took_nothing_since(&self.beside)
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
        }
    }

    fn seen(new: &[&str], elsewhere: &Elsewhere) -> Option<Seen> {
        let looked = Looked {
            roots: [Path::new(ROOT); 2],
            dirty: &["src/menu.js"],
            new,
            elsewhere,
            committed: None,
            at_work: &[],
        };
        looked.sees("/work/harbor/src/menu.js")
    }

    #[test]
    fn an_edit_went_nowhere_only_when_nothing_could_have_taken_it() {
        let quiet = beside(None, Some("a b 10"));
        let edit = seen(&[], &quiet).unwrap();
        assert!(edit.went_nowhere(&quiet), "it was thrown away");
        let stashed = beside(Some("c"), Some("a b 10"));
        assert!(!edit.went_nowhere(&stashed), "a stash was made meanwhile");
        let travelled = beside(None, Some("d a 20"));
        assert!(!edit.went_nowhere(&travelled), "HEAD was somewhere else");

        let unwritten = beside(None, None);
        let blind = seen(&[], &unwritten).unwrap();
        assert!(
            !blind.went_nowhere(&unwritten),
            "where HEAD went is unknown"
        );

        let new = seen(&["src/menu.js"], &quiet).unwrap();
        assert!(!new.went_nowhere(&quiet), "a new file may only be hidden");
        assert_eq!(seen(&["src/other.js"], &quiet), Some(edit));
    }
}
