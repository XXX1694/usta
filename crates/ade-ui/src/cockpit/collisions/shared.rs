use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use super::{Both, Files};
use crate::cockpit::GitView;

pub(super) struct Read {
    pub(super) turns: [u64; 2],
    pub(super) root: PathBuf,
    pub(super) view: Option<Arc<GitView>>,
}

impl Read {
    fn is_the_same(&self, other: &Self) -> bool {
        let is_one_view = match (&self.view, &other.view) {
            (Some(one), Some(other)) => Arc::ptr_eq(one, other),
            (None, None) => true,
            _ => false,
        };
        is_one_view && self.turns == other.turns && self.root == other.root
    }
}

#[derive(Default)]
pub(super) struct Shared {
    known: HashMap<Both, (Read, Files)>,
    asked: HashMap<Both, (Read, Files)>,
}

impl Shared {
    pub(super) fn of(
        &mut self,
        both: Both,
        read: Read,
        compared: impl FnOnce(&Read) -> Files,
    ) -> Files {
        let known = self.known.remove(&both);
        let known = known.filter(|(known, _)| known.is_the_same(&read));
        let (read, files) = known.unwrap_or_else(|| {
            let files = compared(&read);
            (read, files)
        });
        self.asked.insert(both, (read, Arc::clone(&files)));
        files
    }

    pub(super) fn keeps_what_was_asked(&mut self) {
        self.known = std::mem::take(&mut self.asked);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use ade_core::SessionId;
    use ade_git::{Met, Snapshot};

    use super::*;

    fn view() -> Arc<GitView> {
        Arc::new(GitView {
            snapshot: Snapshot {
                root: "/a".into(),
                branch: None,
                head: None,
                committed_at: None,
                elsewhere: ade_git::Elsewhere::default(),
                upstream: None,
                ahead: 0,
                behind: 0,
                files: Vec::new(),
            },
            files: Vec::new(),
            base: None,
            unmerged: 0,
            is_counted: true,
            remote: false,
            server: None,
            repo: None,
            under_way: None,
            merging: None,
            made: Vec::new(),
            earlier: Vec::new(),
        })
    }

    fn read(turns: [u64; 2], root: &str, view: Option<&Arc<GitView>>) -> Read {
        Read {
            turns,
            root: root.into(),
            view: view.cloned(),
        }
    }

    #[test]
    fn a_pair_is_compared_again_only_when_something_it_was_read_from_changed() {
        let both = [SessionId::new(), SessionId::new()];
        let views = [view(), view()];
        let compared = Cell::new(0);
        let mut shared = Shared::default();
        let mut asks = |read: Read| {
            let files = shared.of(both, read, |_| {
                compared.set(compared.get() + 1);
                let path = compared.get().to_string();
                Arc::from([Met { path, places: 0 }])
            });
            shared.keeps_what_was_asked();
            assert_eq!(files[0].path, compared.get().to_string(), "the newest");
            compared.get()
        };
        assert_eq!(asks(read([1, 1], "/a", None)), 1);
        assert_eq!(asks(read([1, 1], "/a", None)), 1, "nothing changed");
        assert_eq!(asks(read([2, 1], "/a", None)), 2, "the first wrote");
        assert_eq!(asks(read([2, 3], "/a", None)), 3, "the second wrote");
        assert_eq!(asks(read([2, 3], "/b", None)), 4, "another folder");
        assert_eq!(asks(read([2, 3], "/b", Some(&views[0]))), 5, "git was read");
        assert_eq!(asks(read([2, 3], "/b", Some(&views[0]))), 5);
        assert_eq!(asks(read([2, 3], "/b", Some(&views[1]))), 6, "and again");
    }

    #[test]
    fn a_pair_nobody_asks_of_is_forgotten() {
        let both = [SessionId::new(), SessionId::new()];
        let mut shared = Shared::default();
        shared.of(both, read([1, 1], "/a", None), |_| Files::default());
        shared.keeps_what_was_asked();
        assert_eq!(shared.known.len(), 1);
        shared.keeps_what_was_asked();
        assert!(shared.known.is_empty());
    }
}
