use ade_core::forge::{Followed, Gate, Joins, Outcome, PrState, Repo, Review};
use ade_core::time;
use ade_git::{ChangeKind, FileDiff, FileStatus, Merging, Snapshot};
use ade_words::{Tongue, here};
use serde_json::json;

use super::*;

fn view() -> GitView {
    GitView {
        snapshot: Snapshot {
            root: "/work/shop".into(),
            branch: Some("coupons".to_owned()),
            head: Some("a1b2c3".to_owned()),
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: None,
            ahead: 0,
            behind: 0,
            files: Vec::new(),
        },
        files: Vec::new(),
        base: Some("main".to_owned()),
        unmerged: 0,
        is_counted: true,
        remote: true,
        server: None,
        repo: None,
        under_way: None,
        merging: None,
        made: Vec::new(),
        earlier: Vec::new(),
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
        not_here: false,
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

#[test]
fn a_message_is_asked_for_only_once_no_file_conflicts() {
    let takes = |view: GitView| Foot::of(&view, false, false).takes_a_message(&view);
    assert!(takes(edited(view())));
    assert!(!takes(conflicted()) && !takes(view()));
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

fn followed(checks: Outcome, state: PrState) -> PrLine {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    let check = json!({ "name": "test", "outcome": checks });
    let seen = json!({
        "id": id, "url": id.page(), "title": "Coupons", "state": state, "is_draft": false,
        "head": "a1b2c3d4e5f6", "branch": "coupons", "base": "main", "from_a_fork": false,
        "joins": Joins::Yes, "gate": Gate::Open, "review": Review::NotNeeded, "checks": [check],
        "changed_at": "2026-12-24T17:39:09Z",
    });
    let mut followed = Followed::found(&id, "coupons");
    followed.seen = Some(serde_json::from_value(seen).unwrap());
    PrLine::of(&followed, time::now()).unwrap()
}

fn beside(view: &GitView, pr: PrLine) -> Foot {
    Foot::of(view, true, false).with(Some(pr), view)
}

#[test]
fn a_pr_takes_the_line_once_nothing_here_comes_before_it() {
    let _english = here(Tongue::English);
    let failed = || followed(Outcome::Failed, PrState::Open);
    let there = sent(with(3), 0, 0);
    let foot = beside(&there, failed());
    assert_eq!(foot.line, "PR 42: test failed");
    assert_eq!(foot.next, Some(Next::Pr(PrStep::SeeWhatFailed)));
    assert_eq!(foot.others, [Other::Pr(PrOther::OpenPage), Other::Merge]);
    assert_eq!(foot.over, None);
    for (view, line, next) in [
        (edited(sent(with(3), 0, 0)), "1 file", Next::Commit),
        (
            sent(with(3), 0, 1),
            "The server has 1 newer commit",
            Next::Get,
        ),
        (sent(with(3), 2, 0), "2 commits to push", Next::Push),
        (conflicted(), "1 file conflicts", Next::SeeConflicts),
    ] {
        let foot = beside(&view, failed());
        assert_eq!((foot.line.as_str(), foot.next), (line, Some(next)));
        assert_eq!(foot.over.as_deref(), Some("PR 42: test failed"), "{line}");
        assert_eq!(foot.pr, None);
    }
}

#[test]
fn a_merged_pr_ends_the_work_unless_it_went_on() {
    let _english = here(Tongue::English);
    let merged = || followed(Outcome::Passed, PrState::Merged);
    let branch_is_gone = with(3);
    let foot = beside(&branch_is_gone, merged());
    assert_eq!(foot.line, "PR 42 merged");
    assert_eq!(foot.next, Some(Next::Pr(PrStep::EndSession)));
    let mut went_on = sent(with(4), 1, 0);
    went_on.snapshot.head = Some("9f8e7d".to_owned());
    let foot = beside(&went_on, merged());
    assert_eq!((foot.next, foot.over), (Some(Next::Push), None));
    let foot = beside(&edited(sent(with(3), 0, 0)), merged());
    assert_eq!(foot.next, Some(Next::Commit));
    assert_eq!(foot.over.as_deref(), Some("PR 42 merged"));
}

#[test]
fn without_a_pr_the_foot_is_what_it_was() {
    let view = sent(with(3), 0, 0);
    let foot = Foot::of(&view, false, false);
    assert_eq!(foot.clone().with(None, &view), foot);
    assert_eq!(foot.next, Some(Next::OpenPr));
}

#[test]
fn a_merge_is_not_given_up_from_under_an_agent_at_work() {
    let _here = here(Tongue::English);
    let merging = Merging {
        other: "main".to_owned(),
        left: Vec::new(),
        settled: vec!["cart.rs".to_owned()],
    };
    let view = GitView {
        merging: Some(merging.into()),
        ..view()
    };
    for (is_changing, others) in [
        (false, vec![Other::GiveUpMerge, Other::Terminal]),
        (true, vec![Other::Terminal]),
    ] {
        let foot = Foot::of(&view, false, is_changing);
        assert_eq!(foot.next, Some(Next::FinishMerge));
        assert_eq!(foot.others, others);
    }
}

#[test]
fn where_nothing_was_done_nobody_is_sent_to_the_server() {
    let _english = here(Tongue::English);
    let main = on_main(view());
    let foot = Foot::of(&main, false, false).when_nothing_was_done(&main);
    assert_eq!(
        (foot.next, foot.others.as_slice()),
        (None, &[Other::Push][..])
    );
    assert!(foot.only_tells());
    assert_eq!(foot.line, "Not on the server yet");
    let own = sent(with(3), 1, 0);
    let foot = Foot::of(&own, false, false);
    assert_eq!(foot.clone().when_nothing_was_done(&own), foot);
}

#[test]
fn without_a_sign_in_the_step_is_to_get_in() {
    let _english = here(Tongue::English);
    let there = GitView {
        repo: Repo::at("git@github.com:harbor/app.git"),
        ..sent(with(3), 0, 0)
    };
    let through = |view: &GitView, way| Foot::of(view, false, false).through(way, view);
    let foot = through(&there, Some(WayIn::Install));
    assert_eq!(foot.next, Some(Next::Enter(WayIn::Install)));
    assert_eq!(foot.others, [Other::OpenThere], "a browser needs no gh");
    let needs = foot.needs.unwrap();
    assert_eq!(needs.told, "To open a PR from here, Usta needs gh");
    assert_eq!(needs.command.as_deref(), Some("brew install gh"));
    let signs_in = through(&there, Some(WayIn::SignIn));
    assert_eq!(signs_in.needs.unwrap().command, None);
    let foot = through(&edited(there.clone()), Some(WayIn::SignIn));
    assert_eq!((foot.next, foot.needs), (Some(Next::Commit), None));
    assert_eq!(foot.others, [Other::OpenThere, Other::DiscardAll]);
    assert_eq!(through(&there, None).next, Some(Next::OpenPr));
}

#[test]
fn the_count_over_the_list_is_the_count_of_the_list() {
    let _english = here(Tongue::English);
    let listed = |number| ade_git::Made {
        id: ade_git::CommitId::numbered(number),
        at: 0,
        subject: "Add a price".to_owned(),
        paths: Vec::new(),
        files: 1,
        added: 1,
        removed: 0,
    };
    let two = GitView {
        made: vec![listed(1), listed(2)],
        server: Some("GitHub"),
        ..with(1)
    };
    let foot = Foot::of(&sent(two, 0, 0), false, false);
    assert_eq!(foot.line, "2 commits, all on GitHub");
}
