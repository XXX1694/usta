use ade_core::forge::{Followed, PrState, Repo};
use ade_core::time;
use ade_git::{ChangeKind, CommitId, FileDiff, Made, Snapshot};
use ade_words::{Tongue, here};
use serde_json::json;

use super::*;
use crate::forge::PrLine;

const HEAD: &str = "a1b2c3d";

fn view(unmerged: u32) -> GitView {
    let made = Made {
        id: CommitId::numbered(1),
        at: 0,
        subject: "Face ID on the sign-in screen".to_owned(),
        paths: Vec::new(),
        files: 4,
        added: 30,
        removed: 0,
    };
    GitView {
        snapshot: Snapshot {
            root: "/work/harbor".into(),
            branch: Some("feature/face-id".to_owned()),
            head: Some(HEAD.to_owned()),
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: None,
            ahead: 0,
            behind: 0,
            files: Vec::new(),
        },
        files: Vec::new(),
        base: Some("main".to_owned()),
        unmerged,
        is_counted: true,
        remote: true,
        server: Some("GitHub"),
        repo: None,
        under_way: None,
        merging: None,
        made: vec![made; usize::from(unmerged > 0)],
        earlier: Vec::new(),
    }
}

fn edited(view: GitView) -> GitView {
    let file = FileDiff {
        path: "lib/auth/face_id.dart".to_owned(),
        old_path: None,
        kind: ChangeKind::Modified,
        staged: false,
        added: 11,
        removed: 0,
        binary: false,
        too_large: false,
        not_here: false,
        stamp: None,
        hunks: Vec::new(),
    };
    GitView {
        files: vec![file],
        made: Vec::new(),
        ..view
    }
}

fn sent(view: GitView) -> GitView {
    GitView {
        snapshot: Snapshot {
            upstream: Some("origin/feature/face-id".to_owned()),
            ..view.snapshot
        },
        ..view
    }
}

fn local(view: GitView) -> GitView {
    GitView {
        remote: false,
        server: None,
        ..view
    }
}

fn followed(state: PrState, check: &str) -> PrLine {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    let seen = json!({
        "id": id, "url": id.page(), "title": "Face ID", "state": state, "is_draft": false,
        "head": "a1b2c3d4e5f6", "branch": "feature/face-id", "base": "main",
        "from_a_fork": false, "joins": "yes", "gate": "open", "review": "not_needed",
        "checks": [{ "name": "test", "outcome": check }], "changed_at": "2026-12-24T17:39:09Z",
    });
    let mut followed = Followed::found(&id, "feature/face-id");
    followed.seen = Some(serde_json::from_value(seen).unwrap());
    PrLine::of(&followed, time::now()).unwrap()
}

fn road(view: &GitView, can_merge: bool, pr: Option<PrLine>) -> Option<Road> {
    let foot = Foot::of(view, can_merge, false).with(pr, view);
    Road::of(view, &foot)
}

#[test]
fn the_road_leads_from_the_edits_to_the_merge() {
    let open = || Some(followed(PrState::Open, "passed"));
    let steps = [
        (edited(view(0)), None, Some(Stop::Commit)),
        (view(1), None, Some(Stop::Push)),
        (sent(view(1)), None, Some(Stop::Pr)),
        (sent(view(1)), open(), Some(Stop::Pr)),
        (
            sent(view(1)),
            Some(followed(PrState::Merged, "passed")),
            None,
        ),
    ];
    for (view, pr, stop) in steps {
        let road = road(&view, false, pr).unwrap();
        assert_eq!(road.stops, ALL, "one line for the whole way");
        assert_eq!((road.stop(), road.is_over()), (stop, stop.is_none()));
        assert!(!road.needs_you);
    }
}

#[test]
fn a_failed_check_waits_at_the_pr_and_an_edit_leads_back_to_the_beginning() {
    let failed = || Some(followed(PrState::Open, "failed"));
    let stands = road(&sent(view(1)), false, failed()).unwrap();
    assert!(stands.needs_you);
    assert_eq!(stands.stop(), Some(Stop::Pr), "the merge is not next yet");
    let again = road(&edited(sent(view(1))), false, failed()).unwrap();
    assert_eq!(again.stop(), Some(Stop::Commit));
    assert!(again.has_passed(2), "the PR is there all the while");
    assert!(!again.needs_you, "the way out is the commit");
}

#[test]
fn without_a_server_the_road_is_as_long_as_it_can_be_walked() {
    let alone = road(&local(view(1)), false, None).unwrap();
    assert_eq!(alone.stops, [Stop::Commit]);
    assert!(alone.is_over() && !alone.is_a_line());
    let merges = road(&local(view(1)), true, None).unwrap();
    assert_eq!(merges.stops, [Stop::Commit, Stop::Merged]);
    assert_eq!(merges.stop(), Some(Stop::Merged));
}

#[test]
fn where_there_is_nothing_to_do_there_is_no_road() {
    assert_eq!(road(&view(0), false, None), None);
    let mut nowhere = edited(view(0));
    nowhere.snapshot.branch = None;
    assert_eq!(road(&nowhere, false, None), None);
}

#[test]
fn the_road_says_where_one_stands() {
    let _english = here(Tongue::English);
    let push = road(&view(1), false, None).unwrap();
    assert_eq!(push.spoken(), "Step 2 of 4: Push");
    let merged = Some(followed(PrState::Merged, "passed"));
    let over = road(&sent(view(1)), false, merged).unwrap();
    assert_eq!(over.spoken(), "Merged");
    let waits = over.before_its_end();
    assert_eq!(waits.stop(), Some(Stop::Merged), "until the button says it");
    assert_eq!(waits.spoken(), "Step 4 of 4: Merge", "not merged yet");
}
