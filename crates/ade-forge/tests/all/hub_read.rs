use ade_forge::{
    Door, Gate, Joins, Lack, Marks, Outcome, Pr, PrState, Proven, Read, Review, Stands,
};
use chrono::DateTime;
use serde_json::{Value, json};

use crate::pretend::{Pretend, Says};
use crate::said::{
    HEAD, PULLS, answered, api, hub, marks, plain_api, pr, pr_42, run, runs, same, statuses, told,
};

fn read(changes: Value, jobs: &[(&str, Value)]) -> Pr {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let mut tool = told(&room, &pr(changes));
    for (place, job) in jobs {
        tool = tool.on(&plain_api(place), Says::printed(&job.to_string()));
    }
    match hub(tool).read(&pr_42(), None).unwrap() {
        Read::New(pr, _) => pr,
        Read::Same => panic!("nothing was known yet"),
    }
}

fn job(steps: &[(&str, &str)], runner: u64) -> Value {
    let steps: Vec<Value> = steps
        .iter()
        .map(|(name, conclusion)| json!({"name": name, "conclusion": conclusion}))
        .collect();
    json!({"runner_id": runner, "steps": steps})
}

#[test]
fn a_pr_is_read_with_what_a_person_decides_by() {
    let checks = json!([
        run("test", "COMPLETED", "SUCCESS", 1),
        run("lint", "COMPLETED", "NEUTRAL", 2),
        run("publish", "COMPLETED", "SKIPPED", 3),
        {"__typename": "StatusContext", "context": "deploy", "state": "SUCCESS",
         "targetUrl": "https://ci.example/7", "startedAt": "0001-01-01T00:00:00Z"},
    ]);
    let pr = read(json!({"statusCheckRollup": checks}), &[]);
    assert_eq!(pr.title, "Uneven splits for shared expenses");
    assert_eq!((pr.head.as_str(), pr.base.as_str()), (HEAD, "main"));
    assert_eq!((pr.files, pr.added, pr.removed), (8, 99, 10));
    assert_eq!((pr.closes.as_slice(), pr.commit_count), (&[12][..], 1));
    assert_eq!(pr.commits[0].author, "maria");
    assert_eq!((pr.joins, pr.gate), (Joins::Yes, Gate::Open));
    assert_eq!(pr.checks.len(), 4);
    assert_eq!(pr.checks[0].took().unwrap().num_seconds(), 220);
    assert_eq!(pr.checks[0].job.unwrap().job, 1);
    assert_eq!((&pr.checks[3].link, pr.checks[3].began_at), (&None, None));
    let ready = Stands::Ready {
        proven: Proven::All,
        may_merge: true,
    };
    assert_eq!(pr.stands(), ready);
}

#[test]
fn every_word_of_github_about_a_check_has_a_meaning() {
    for (status, conclusion, outcome) in [
        ("QUEUED", "", Outcome::Waits),
        ("REQUESTED", "", Outcome::Waits),
        ("WAITING", "", Outcome::Waits),
        ("PENDING", "", Outcome::Waits),
        ("IN_PROGRESS", "", Outcome::Runs),
        ("COMPLETED", "SUCCESS", Outcome::Passed),
        ("COMPLETED", "NEUTRAL", Outcome::Passed),
        ("COMPLETED", "CANCELLED", Outcome::Cancelled),
        ("COMPLETED", "STALE", Outcome::Cancelled),
        ("COMPLETED", "SKIPPED", Outcome::Skipped),
        ("COMPLETED", "ACTION_REQUIRED", Outcome::NeedsAPerson),
        ("COMPLETED", "STARTUP_FAILURE", Outcome::NotRun),
        ("COMPLETED", "PAUSED", Outcome::Unknown("PAUSED".to_owned())),
        ("HELD", "", Outcome::Unknown("HELD".to_owned())),
    ] {
        let check = run("test", status, conclusion, 1);
        let pr = read(
            json!({"statusCheckRollup": [check]}),
            &[("repos/harbor/app/actions/jobs/1", job(&[], 5))],
        );
        assert_eq!(pr.checks[0].outcome, outcome, "{status} {conclusion}");
    }
}

#[test]
fn cancelled_checks_are_neither_a_failure_nor_a_success() {
    let mut checks: Vec<Value> = (1..=5)
        .map(|job| run(&format!("check {job}"), "COMPLETED", "SUCCESS", job))
        .collect();
    checks.push(run("build", "COMPLETED", "CANCELLED", 6));
    checks.push(run("publish", "COMPLETED", "CANCELLED", 7));
    let pr = read(
        json!({"statusCheckRollup": checks}),
        &[
            (
                "repos/harbor/app/actions/jobs/6",
                job(&[("Build", "cancelled")], 5),
            ),
            ("repos/harbor/app/actions/jobs/7", job(&[], 0)),
            (
                "repos/harbor/app/actions/runs/7",
                json!({"conclusion": "cancelled"}),
            ),
        ],
    );
    let proven = Proven::Cancelled {
        passed: 5,
        cancelled: 2,
    };
    let stands = Stands::Ready {
        proven,
        may_merge: true,
    };
    assert_eq!(pr.stands(), stands);
}

#[test]
fn a_failure_without_a_failed_step_is_a_check_that_was_not_run() {
    let failed = [("Set up", "success"), ("flutter test", "failure")];
    let checks = json!([
        run("test", "COMPLETED", "FAILURE", 1),
        run("golden", "COMPLETED", "FAILURE", 2),
        run("slow", "COMPLETED", "TIMED_OUT", 3),
    ]);
    let late = [("Set up", "success"), ("Wait", "cancelled")];
    let pr = read(
        json!({"statusCheckRollup": checks, "mergeStateStatus": "UNSTABLE"}),
        &[
            ("repos/harbor/app/actions/jobs/1", job(&failed, 5)),
            ("repos/harbor/app/actions/jobs/2", job(&[], 0)),
            ("repos/harbor/app/actions/jobs/3", job(&late, 5)),
        ],
    );
    let told = |place: usize| {
        let check = &pr.checks[place];
        (check.outcome.clone(), check.failed_step.as_deref())
    };
    assert_eq!(told(0), (Outcome::Failed, Some("flutter test")));
    assert_eq!(told(1), (Outcome::NotRun, None));
    assert_eq!(told(2), (Outcome::Failed, Some("Wait")));
}

#[test]
fn a_job_no_machine_took_makes_a_run_that_was_not_run() {
    let checks = json!([
        run("build", "COMPLETED", "CANCELLED", 1),
        run("publish", "COMPLETED", "SKIPPED", 2),
    ]);
    let pr = read(
        json!({"statusCheckRollup": checks}),
        &[
            ("repos/harbor/app/actions/jobs/1", job(&[], 0)),
            (
                "repos/harbor/app/actions/runs/7",
                json!({"conclusion": "failure"}),
            ),
        ],
    );
    assert_eq!(pr.stands(), Stands::NotRun(vec!["build".to_owned()]));
}

#[test]
fn of_two_checks_of_one_name_the_later_one_counts() {
    let mut first = run("test", "COMPLETED", "FAILURE", 1);
    first["startedAt"] = json!("2026-12-24T10:00:00Z");
    let second = run("test", "COMPLETED", "SUCCESS", 2);
    for checks in [json!([first, second]), json!([second, first])] {
        let pr = read(json!({"statusCheckRollup": checks}), &[]);
        assert_eq!(pr.checks.len(), 1);
        assert_eq!(pr.checks[0].outcome, Outcome::Passed);
    }
}

#[test]
fn github_that_still_thinks_is_not_a_conflict_and_a_merged_pr_is_merged() {
    let unknown = json!({"mergeable": "UNKNOWN", "mergeStateStatus": "UNKNOWN"});
    assert_eq!(read(unknown.clone(), &[]).stands(), Stands::NotSaidYet);
    let dirty = json!({"mergeable": "CONFLICTING", "mergeStateStatus": "DIRTY"});
    assert_eq!(read(dirty, &[]).stands(), Stands::Conflicts);
    let mut merged = unknown;
    merged["state"] = json!("MERGED");
    merged["mergeCommit"] = json!({"oid": "34ce3783"});
    merged["statusCheckRollup"] = json!([run("test", "IN_PROGRESS", "", 1)]);
    let pr = read(merged, &[]);
    assert_eq!((pr.state, pr.stands()), (PrState::Merged, Stands::Merged));
    assert_eq!(pr.merged_as.as_deref(), Some("34ce3783"));
}

#[test]
fn whoever_asks_for_changes_is_named() {
    let maria = json!([
        {"author": {"login": "maria"}, "state": "CHANGES_REQUESTED"},
        {"author": {"login": "devon"}, "state": "COMMENTED"},
        {"author": null, "state": "APPROVED"},
    ]);
    for decision in ["CHANGES_REQUESTED", ""] {
        let pr = read(
            json!({"latestReviews": maria, "reviewDecision": decision, "mergeStateStatus": "BLOCKED"}),
            &[],
        );
        assert_eq!(pr.review, Review::ChangesRequested);
        assert_eq!(pr.stands(), Stands::ChangesAsked(vec!["maria".to_owned()]));
    }
}

#[test]
fn nothing_new_on_the_server_costs_no_whole_reading() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let head = json!({"number": 42, "head": {"sha": HEAD}});
    let none = json!({"total_count": 0});
    let tool = room
        .tool("gh")
        .on(&api(PULLS), answered("\"pr-1\"", &head))
        .then(same())
        .on(&api(&runs()), answered("W/\"runs-1\"", &none))
        .then(same())
        .then(answered("W/\"runs-2\"", &none))
        .on(&api(&statuses()), answered("\"status-1\"", &none))
        .then(same())
        .on(&["pr", "view"], Says::printed(&pr(json!({})).to_string()))
        .on(
            &["api", "--hostname", "github.com", "graphql"],
            Says::printed(&crate::said::quiet_talk().to_string()),
        );
    let hub = hub(tool);
    let whole = |room: &Pretend| {
        let lines = room.lines();
        lines.iter().filter(|line| line.contains("pr view")).count()
    };
    let Read::New(_, marks) = hub.read(&pr_42(), None).unwrap() else {
        panic!("nothing was known yet");
    };
    assert_eq!(whole(&room), 1);
    assert_eq!(hub.read(&pr_42(), Some(&marks)).unwrap(), Read::Same);
    assert_eq!(whole(&room), 1);
    let asked = room.lines();
    let wants = |mark: &str| asked.iter().any(|line| line.contains(mark));
    assert!(wants("If-None-Match: \"pr-1\"") && wants("If-None-Match: W/\"runs-1\""));
    let third = hub.read(&pr_42(), Some(&marks)).unwrap();
    assert!(matches!(third, Read::New(_, newer) if newer != marks));
    assert_eq!(whole(&room), 2);
}

#[test]
fn a_new_commit_is_asked_about_without_the_marks_of_the_old_one() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let newer = "4c1d9e0000000000000000000000000000000000";
    let none = json!({});
    let there = |what: &str| format!("repos/harbor/app/commits/{newer}/{what}");
    let tool = told(&room, &pr(json!({})));
    let Read::New(_, marks) = hub(tool).read(&pr_42(), None).unwrap() else {
        panic!("nothing was known yet");
    };
    let next = Pretend::within(&folder.path().join("next"));
    let tool = next
        .tool("gh")
        .on(
            &api(PULLS),
            answered("\"pr-2\"", &json!({"head": {"sha": newer}})),
        )
        .on(
            &api(&there("check-runs?per_page=100")),
            answered("\"a\"", &none),
        )
        .on(&api(&there("status")), answered("\"b\"", &none))
        .on(
            &["pr", "view"],
            Says::printed(&pr(json!({"headRefOid": newer})).to_string()),
        )
        .on(
            &["api", "--hostname", "github.com", "graphql"],
            Says::printed(&crate::said::quiet_talk().to_string()),
        );
    let read = hub(tool).read(&pr_42(), Some(&marks)).unwrap();
    assert!(matches!(read, Read::New(pr, _) if pr.head == newer));
    let lines = next.lines();
    let old = lines.iter().filter(|line| line.contains("If-None-Match"));
    assert_eq!(old.count(), 1);
}

fn refused(says: Says) -> Lack {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let hub = hub(room.tool("gh").on(&["api"], says));
    hub.read(&pr_42(), None).unwrap_err()
}

#[test]
fn a_refusal_says_what_is_missing() {
    let sign_in = "To get started with GitHub CLI, please run:  gh auth login";
    assert_eq!(refused(Says::failed(4, sign_in)), Lack::NoSignIn);
    let expired = "gh: Bad credentials (HTTP 401)";
    assert_eq!(refused(Says::failed(1, expired)), Lack::SignInExpired);
    let offline = "dial tcp 127.0.0.1:9: connect: connection refused";
    assert_eq!(refused(Says::failed(1, offline)), Lack::Offline);
    let limited = Says::does(
        "printf 'HTTP/2.0 403 Forbidden\\r\\nX-Ratelimit-Remaining: 0\\r\\nX-Ratelimit-Reset: 1798000600\\r\\n\\r\\n{}'\n\
         echo 'gh: API rate limit exceeded (HTTP 403)' >&2\nexit 1",
    );
    let until = DateTime::from_timestamp(1_798_000_600, 0);
    assert_eq!(refused(limited), Lack::Limited { until });
    let odd = Says::printed("HTTP/2.0 200 OK\r\n\r\n<html>");
    assert!(matches!(refused(odd), Lack::TooOld(_)));
}

#[test]
fn a_program_that_is_not_there_is_said_so() {
    let nowhere = ade_core::program::Program::at("/nowhere/gh");
    let lack = ade_forge::Hub::new(nowhere).read(&pr_42(), None);
    assert_eq!(lack.unwrap_err(), Lack::NoProgram);
}

#[test]
fn a_sign_in_that_lives_in_the_shell_is_found_once() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let list = "if [ -z \"$PRETEND_SIGN_IN\" ]; then echo 'run:  gh auth login' >&2; exit 4; fi\nprintf '[]'";
    let tool = room.tool("gh").on(&["pr", "list"], Says::does(list));
    let shell = folder.path().join("shell");
    crate::script::script(
        &shell,
        "export PRETEND_SIGN_IN=yes\necho welcome\nshift 2\nexec /bin/sh \"$@\"",
    );
    let hub = hub(tool).or_as_in_the_terminal(&shell);
    let found = hub.find(&crate::said::harbor(), "main", &|_| true);
    assert_eq!(found, Ok(Vec::new()));
    assert_eq!(room.lines().len(), 2);
    let again = hub.find(&crate::said::harbor(), "main", &|_| true);
    assert_eq!((again, room.lines().len()), (Ok(Vec::new()), 3));
}

#[test]
fn marks_say_nothing_until_something_was_read() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let hub = hub(marks(&room).on(&["pr", "view"], Says::failed(1, "GraphQL: something broke")));
    let lack = hub.read(&pr_42(), Some(&Marks::default())).unwrap_err();
    assert_eq!(lack, Lack::Said("GraphQL: something broke".to_owned()));
}
