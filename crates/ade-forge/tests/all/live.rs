use std::env;

use ade_core::program::{Program, find_program};
use ade_forge::{Door, Hub, Lack, Merging, Outcome, Pr, PrId, PrState, Read, Repo, Stands, cut};

const NEAR: usize = 12;
const LOOKS: usize = 4;
const NOBODY_SAW: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f80911223344";

fn told(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is not said"))
}

fn hub() -> Hub {
    Hub::new(Program::at(find_program("gh", &[]).unwrap()))
}

fn repo() -> Repo {
    Repo::at(&told("USTA_LIVE_REPO")).unwrap()
}

fn only_one_on(hub: &Hub, branch: &str) -> PrId {
    let found = hub.find(&repo(), branch, &|_| true).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

fn seen(hub: &Hub, id: &PrId) -> Pr {
    match hub.read(id, None).unwrap() {
        Read::New(pr, _) => pr,
        Read::Same => panic!("nothing was known before"),
    }
}

#[test]
#[ignore = "needs a repository on GitHub"]
fn a_red_check_is_read_with_its_reason() {
    let hub = hub();
    let id = only_one_on(&hub, &told("USTA_LIVE_RED"));
    let Read::New(pr, marks) = hub.read(&id, None).unwrap() else {
        panic!("nothing was known before");
    };
    assert_eq!(pr.stands(), Stands::Failed(vec!["test".to_owned()]));
    let failed: Vec<_> = pr.failed().collect();
    assert_eq!(failed[0].failed_step.as_deref(), Some("shares"));
    let log = hub.log(&id, failed[0].job.unwrap()).unwrap();
    let cut = cut(&String::from_utf8_lossy(&log), NEAR).unwrap();
    assert!(cut.near.contains("  Actual: 99"), "{}", cut.near);
    let mut known = marks;
    let is_quiet = (0..LOOKS).any(|_| match hub.read(&id, Some(&known)).unwrap() {
        Read::Same => true,
        Read::New(_, marks) => {
            known = marks;
            false
        }
    });
    assert!(is_quiet, "an answer that did not change is heard as such");
    let threads = hub.threads(&id).unwrap();
    assert!(threads.iter().all(|thread| !thread.notes.is_empty()));
    assert!(!hub.rules(&repo()).unwrap().ways.is_empty());
}

#[test]
#[ignore = "needs a repository on GitHub"]
fn a_green_pr_is_merged_only_at_the_commit_that_was_seen() {
    let hub = hub();
    let branch = told("USTA_LIVE_GREEN");
    let id = only_one_on(&hub, &branch);
    let pr = seen(&hub, &id);
    assert!(pr.checks.iter().all(|it| it.outcome == Outcome::Passed));
    assert!(matches!(
        pr.stands(),
        Stands::Ready {
            may_merge: true,
            ..
        }
    ));
    let early = hub.merge(&id, Merging::Squash, NOBODY_SAW);
    assert_eq!(early, Err(Lack::Moved));
    assert_eq!(seen(&hub, &id).state, PrState::Open);

    hub.merge(&id, Merging::Squash, &pr.head).unwrap();

    let merged = seen(&hub, &id);
    assert_eq!(merged.state, PrState::Merged);
    assert!(merged.merged_as.is_some());
    let moved = hub.delete_branch(&repo(), &branch, NOBODY_SAW);
    assert_eq!(moved, Err(Lack::Moved));
    hub.delete_branch(&repo(), &branch, &pr.head).unwrap();
    hub.delete_branch(&repo(), &branch, &pr.head).unwrap();
    assert_eq!(hub.find(&repo(), &branch, &|_| false), Ok(Vec::new()));
}

#[test]
#[ignore = "needs a repository on GitHub"]
fn an_issue_is_read_without_its_hidden_text_and_closed() {
    let hub = hub();
    let number = told("USTA_LIVE_ISSUE").parse().unwrap();
    let (issue, body) = hub.issue(&repo(), number).unwrap();
    assert!(issue.is_open && body.hid_something);
    assert!(!body.text.contains("--admin"), "{}", body.text);
    hub.close_issue(&repo(), number).unwrap();
    assert!(!hub.issue(&repo(), number).unwrap().0.is_open);
    let missing = hub.issue(&repo(), 999_999).unwrap_err();
    assert!(matches!(missing, Lack::NotSeen { .. }), "{missing:?}");
}
