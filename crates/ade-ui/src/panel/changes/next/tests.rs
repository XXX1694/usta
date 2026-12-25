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
        server: None,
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
    use Other::{AddServer, AskToResolve, DiscardAll, Merge, OpenPr, Push, Terminal};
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
            Some(Next::SeeConflicts),
            vec![AskToResolve],
        ),
        (
            halfway,
            false,
            "A merge is not finished",
            None,
            vec![Terminal],
        ),
        (edited(view()), false, "1 file", commit, vec![DiscardAll]),
        (
            edited(with(2)),
            true,
            "1 file",
            commit,
            vec![Push, OpenPr, Merge, DiscardAll],
        ),
        (
            local(edited(view())),
            false,
            "1 file",
            commit,
            vec![AddServer, DiscardAll],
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
        (
            nowhere,
            false,
            "Not on a branch",
            Some(Next::BeginBranch),
            vec![],
        ),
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
fn a_server_with_a_name_is_called_by_it() {
    let _here = here(Tongue::English);
    let named = |view: GitView| GitView {
        server: Some("GitHub"),
        ..view
    };
    let line = |view: GitView| Foot::of(&named(view), false, false).line;
    assert_eq!(line(sent(with(3), 0, 0)), "3 commits, all on GitHub");
    let base = sent(on_main(view()), 0, 0);
    assert_eq!(line(base), "Everything is on GitHub");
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
    let discards = foot.others.contains(&Other::DiscardAll);
    assert!(!discards, "nothing is taken from under an agent at work");
}
