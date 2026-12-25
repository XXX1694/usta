use ade_forge::{Door, JobId, Lack, Merging};
use serde_json::{Value, json};

use crate::pretend::{Pretend, Says};
use crate::said::{harbor, hub, pr_42};

fn listed(number: u64, state: &str, head: &str, at: &str) -> Value {
    json!({
        "number": number,
        "state": state,
        "headRefOid": head,
        "isCrossRepository": false,
        "updatedAt": at,
    })
}

fn found(listed: Value, is_known_here: impl Fn(&str) -> bool) -> Vec<u64> {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let hub = hub(room.tool("gh").on(
        &[
            "pr",
            "list",
            "-R",
            "github.com/harbor/app",
            "--head=feature/splits",
        ],
        Says::printed(&listed.to_string()),
    ));
    let found = hub.find(&harbor(), "feature/splits", &is_known_here);
    found.unwrap().iter().map(|pr| pr.number).collect()
}

#[test]
fn a_branch_finds_its_open_pr_the_freshest_first() {
    let listed = json!([
        listed(40, "OPEN", "aaa", "2026-12-20T10:00:00Z"),
        listed(39, "MERGED", "bbb", "2026-12-24T10:00:00Z"),
        listed(42, "OPEN", "ccc", "2026-12-23T10:00:00Z"),
    ]);
    assert_eq!(found(listed, |_| false), [42, 40]);
}

#[test]
fn a_branch_named_like_an_old_one_does_not_get_its_pr() {
    let listed = json!([
        listed(40, "MERGED", "aaa", "2026-12-20T10:00:00Z"),
        listed(39, "CLOSED", "bbb", "2026-12-19T10:00:00Z"),
    ]);
    assert_eq!(found(listed.clone(), |_| false), [0; 0]);
    assert_eq!(found(listed.clone(), |head| head == "bbb"), [39]);
    assert_eq!(found(listed, |_| true), [40]);
}

#[test]
fn a_pr_from_a_fork_with_the_same_branch_is_not_ours() {
    let mut foreign = listed(41, "OPEN", "aaa", "2026-12-24T10:00:00Z");
    foreign["isCrossRepository"] = json!(true);
    assert_eq!(found(json!([foreign]), |_| true), [0; 0]);
}

#[test]
fn a_branch_that_looks_like_a_flag_stays_a_branch() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let hub = hub(room.tool("gh").on(&["pr", "list"], Says::printed("[]")));
    assert_eq!(hub.find(&harbor(), "--web", &|_| true), Ok(Vec::new()));
    let calls = room.calls();
    assert!(calls[0].args.iter().any(|arg| arg == "--head=--web"));
}

#[test]
fn the_rules_of_the_repository_say_how_it_is_merged() {
    let rules = |squash: bool, permission: &str| {
        let folder = tempfile::tempdir().unwrap();
        let room = Pretend::within(folder.path());
        let told = json!({
            "squashMergeAllowed": squash,
            "mergeCommitAllowed": !squash,
            "rebaseMergeAllowed": false,
            "viewerDefaultMergeMethod": "MERGE",
            "viewerPermission": permission,
            "defaultBranchRef": {"name": "main"},
            "deleteBranchOnMerge": true,
        });
        let tool = room.tool("gh").on(
            &["repo", "view", "github.com/harbor/app", "--json"],
            Says::printed(&told.to_string()),
        );
        hub(tool).rules(&harbor()).unwrap()
    };
    let only_squash = rules(true, "WRITE");
    assert_eq!(only_squash.ways, [Merging::Squash]);
    assert_eq!(only_squash.way(None), Some(Merging::Squash));
    assert!(only_squash.may_merge && only_squash.deletes_branch);
    assert_eq!(only_squash.base, "main");
    for reader in ["READ", "TRIAGE", "", "SOMETHING"] {
        assert!(!rules(false, reader).may_merge, "{reader}");
    }
}

#[test]
fn a_log_is_what_failed_and_an_empty_one_is_empty() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let view = ["run", "view", "7", "-R", "github.com/harbor/app", "--job"];
    let of = |job: &'static str| [&view[..], &[job, "--log-failed"]].concat();
    let tool = room
        .tool("gh")
        .on(
            &of("1"),
            Says::printed("test\tflutter test\tExpected: 34\n"),
        )
        .on(&of("2"), Says::silent())
        .on(&of("3"), Says::failed(1, "failed to get run log: HTTP 404"));
    let hub = hub(tool);
    let log = |job: u64| hub.log(&pr_42(), JobId { run: 7, job });
    assert_eq!(log(1).unwrap(), b"test\tflutter test\tExpected: 34\n");
    assert_eq!(log(2), Ok(Vec::new()));
    assert_eq!(log(3), Err(Lack::NotSeen { account: None }));
}
