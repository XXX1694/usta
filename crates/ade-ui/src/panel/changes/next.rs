use ade_git::Halfway;
use ade_words as say;

use crate::cockpit::GitView;

const ORIGIN: &str = "origin/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Next {
    Commit,
    Get,
    Push,
    OpenPr,
    Merge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Other {
    Push,
    OpenPr,
    Merge,
    AddServer,
    Terminal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Foot {
    pub(super) line: String,
    pub(super) next: Option<Next>,
    pub(super) others: Vec<Other>,
}

fn is_on_a_copy_of_its_own(view: &GitView) -> bool {
    let snapshot = &view.snapshot;
    let own = snapshot
        .branch
        .as_ref()
        .map(|branch| format!("{ORIGIN}{branch}"));
    own.is_some() && snapshot.upstream == own
}

fn unfinished(what: Halfway) -> &'static str {
    match what {
        Halfway::Merge => say::next::a_merge(),
        Halfway::Rebase => say::next::a_rebase(),
        _ => say::next::half_done(),
    }
}

fn known(all: impl IntoIterator<Item = Option<Other>>) -> Vec<Other> {
    all.into_iter().flatten().collect()
}

impl Foot {
    fn stands(line: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            next: None,
            others: Vec::new(),
        }
    }

    fn does(line: impl Into<String>, next: Next, others: Vec<Other>) -> Self {
        Self {
            line: line.into(),
            next: Some(next),
            others,
        }
    }

    fn offers(line: impl Into<String>, others: Vec<Other>) -> Self {
        Self {
            others,
            ..Self::stands(line)
        }
    }

    pub(super) fn of(view: &GitView, can_merge: bool, is_changing: bool) -> Self {
        let snapshot = &view.snapshot;
        let clashes = snapshot.files.iter().filter(|file| file.is_conflicted());
        let clashes = clashes.count();
        if clashes > 0 {
            let line = say::next::conflicts(clashes);
            return Self::offers(line, vec![Other::Terminal]);
        }
        if let Some(what) = view.under_way {
            return Self::offers(unfinished(what), vec![Other::Terminal]);
        }
        let has_a_branch = snapshot.branch.is_some() && snapshot.head.is_some();
        let own_copy = is_on_a_copy_of_its_own(view);
        let on_base = view.base.is_none() || view.on_base();
        let commits = view.unmerged as usize;
        let unsent = match (own_copy, on_base) {
            (true, _) => Some(snapshot.ahead as usize),
            (false, true) => None,
            (false, false) => Some(commits),
        };
        let can_push = view.remote && has_a_branch && unsent != Some(0);
        let can_open = view.remote && has_a_branch && !on_base && commits > 0;
        let merge = can_merge.then_some(Other::Merge);
        let server = (!view.remote && has_a_branch).then_some(Other::AddServer);
        if !view.files.is_empty() {
            let files = say::next::files(view.files.len());
            let line = match is_changing {
                true => say::next::still_changing(files),
                false => files,
            };
            let push = can_push.then_some(Other::Push);
            let open = can_open.then_some(Other::OpenPr);
            return Self::does(line, Next::Commit, known([push, open, merge, server]));
        }
        if !has_a_branch {
            return Self::stands(match snapshot.head.is_some() {
                true => say::next::no_branch(),
                false => say::next::no_changes(),
            });
        }
        if own_copy && snapshot.behind > 0 {
            let line = say::next::newer_there(snapshot.behind as usize);
            let push = can_push.then_some(Other::Push);
            return Self::does(line, Next::Get, known([push, merge]));
        }
        if can_push {
            let open = can_open.then_some(Other::OpenPr);
            let line = unsent.map(say::next::to_push);
            let line = line.unwrap_or_else(|| say::next::not_sent().to_owned());
            return Self::does(line, Next::Push, known([open, merge]));
        }
        if can_open {
            let line = say::next::all_there(commits);
            return Self::does(line, Next::OpenPr, known([merge]));
        }
        if can_merge {
            let line = say::next::only_here(commits);
            return Self::does(line, Next::Merge, known([server]));
        }
        if !on_base {
            return match commits {
                0 => Self::stands(say::next::no_changes()),
                many => Self::offers(say::next::only_here(many), known([server])),
            };
        }
        match view.remote {
            true => Self::stands(say::next::everything_there()),
            false => Self::offers(say::next::everything_here(), known([server])),
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_git::{ChangeKind, FileDiff, FileStatus, Snapshot};
    use ade_words::{Tongue, here};

    use super::*;

    fn view() -> GitView {
        GitView {
            snapshot: Snapshot {
                root: "/work/shop".into(),
                branch: Some("coupons".to_owned()),
                head: Some("a1b2c3".to_owned()),
                committed_at: None,
                upstream: None,
                ahead: 0,
                behind: 0,
                files: Vec::new(),
            },
            files: Vec::new(),
            base: Some("main".to_owned()),
            unmerged: 0,
            remote: true,
            under_way: None,
        }
    }

    fn edited(view: GitView) -> GitView {
        let file = FileDiff {
            path: "cart.js".to_owned(),
            old_path: None,
            kind: ChangeKind::Modified,
            staged: false,
            added: 1,
            removed: 0,
            binary: false,
            too_large: false,
            stamp: None,
            hunks: Vec::new(),
        };
        GitView {
            files: vec![file],
            ..view
        }
    }

    fn sent(view: GitView, ahead: u32, behind: u32) -> GitView {
        let branch = view.snapshot.branch.clone().unwrap();
        GitView {
            snapshot: Snapshot {
                upstream: Some(format!("origin/{branch}")),
                ahead,
                behind,
                ..view.snapshot
            },
            ..view
        }
    }

    fn with(unmerged: u32) -> GitView {
        GitView { unmerged, ..view() }
    }

    fn on_main(view: GitView) -> GitView {
        let branch = Some("main".to_owned());
        GitView {
            snapshot: Snapshot {
                branch,
                ..view.snapshot
            },
            ..view
        }
    }

    fn local(view: GitView) -> GitView {
        GitView {
            remote: false,
            ..view
        }
    }

    fn conflicted() -> GitView {
        let mut view = edited(view());
        view.snapshot.files = vec![FileStatus {
            path: "cart.js".to_owned(),
            old_path: None,
            staged: None,
            unstaged: Some(ChangeKind::Conflicted),
        }];
        view
    }

    type Row = (GitView, bool, &'static str, Option<Next>, Vec<Other>);

    fn rows() -> Vec<Row> {
        use Other::{AddServer, Merge, OpenPr, Push, Terminal};
        let halfway = GitView {
            under_way: Some(Halfway::Merge),
            ..edited(view())
        };
        let nowhere = GitView {
            snapshot: Snapshot {
                branch: None,
                ..view().snapshot
            },
            ..view()
        };
        let commit = Some(Next::Commit);
        vec![
            (
                conflicted(),
                false,
                "1 file conflicts",
                None,
                vec![Terminal],
            ),
            (
                halfway,
                false,
                "A merge is not finished",
                None,
                vec![Terminal],
            ),
            (edited(view()), false, "1 file", commit, vec![]),
            (
                edited(with(2)),
                true,
                "1 file",
                commit,
                vec![Push, OpenPr, Merge],
            ),
            (
                local(edited(view())),
                false,
                "1 file",
                commit,
                vec![AddServer],
            ),
            (
                sent(with(3), 0, 2),
                false,
                "The server has 2 newer commits",
                Some(Next::Get),
                vec![],
            ),
            (
                with(3),
                true,
                "3 commits to push",
                Some(Next::Push),
                vec![OpenPr, Merge],
            ),
            (
                sent(with(3), 1, 0),
                false,
                "1 commit to push",
                Some(Next::Push),
                vec![OpenPr],
            ),
            (
                sent(with(3), 0, 0),
                true,
                "3 commits, all on the server",
                Some(Next::OpenPr),
                vec![Merge],
            ),
            (
                local(with(3)),
                true,
                "3 commits, only on this Mac",
                Some(Next::Merge),
                vec![AddServer],
            ),
            (
                local(with(3)),
                false,
                "3 commits, only on this Mac",
                None,
                vec![AddServer],
            ),
            (
                sent(on_main(view()), 0, 0),
                false,
                "Everything is on the server",
                None,
                vec![],
            ),
            (
                on_main(view()),
                false,
                "Not on the server yet",
                Some(Next::Push),
                vec![],
            ),
            (
                local(on_main(view())),
                false,
                "Only on this Mac",
                None,
                vec![AddServer],
            ),
            (view(), false, "No changes yet", None, vec![]),
            (nowhere, false, "Not on a branch", None, vec![]),
        ]
    }

    #[test]
    fn every_state_of_git_has_one_next_step() {
        let _here = here(Tongue::English);
        for (view, can_merge, line, next, others) in rows() {
            let foot = Foot::of(&view, can_merge, false);
            assert_eq!(foot.line, line);
            assert_eq!(foot.next, next, "{line}");
            assert_eq!(foot.others, others, "{line}");
        }
    }

    #[test]
    fn a_worktree_that_follows_main_has_nothing_to_push() {
        let mut view = view();
        view.snapshot.upstream = Some("origin/main".to_owned());
        assert_eq!(Foot::of(&view, false, false).next, None);
    }

    #[test]
    fn files_that_still_change_are_told_so() {
        let _here = here(Tongue::English);
        let foot = Foot::of(&edited(view()), false, true);
        assert_eq!(foot.line, "1 file, still changing");
        assert_eq!(foot.next, Some(Next::Commit));
    }
}
