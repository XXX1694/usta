use ade_core::forge::{
    Check, Gate, Joins, Outcome, Pr, PrState, Proven, Repo, Review, Stands, Tally,
};
use chrono::DateTime;

fn check(name: &str, outcome: Outcome) -> Check {
    Check {
        name: name.to_owned(),
        group: "ci".to_owned(),
        outcome,
        job: None,
        link: None,
        failed_step: None,
        began_at: None,
        ended_at: None,
    }
}

fn checks(all: &[(Outcome, usize)]) -> Vec<Check> {
    let named = |(outcome, count): &(Outcome, usize)| {
        let named = |number| check(&format!("{outcome:?}-{number}"), outcome.clone());
        (0..*count).map(named).collect::<Vec<_>>()
    };
    all.iter().flat_map(named).collect()
}

fn pr() -> Pr {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    Pr {
        url: id.page(),
        id,
        title: "Uneven splits".to_owned(),
        state: PrState::Open,
        is_draft: false,
        head: "1a2b3c4".to_owned(),
        branch: "feature/uneven-splits".to_owned(),
        base: "main".to_owned(),
        from_a_fork: false,
        joins: Joins::Yes,
        gate: Gate::Open,
        held_by: None,
        review: Review::NotNeeded,
        asked_by: Vec::new(),
        checks: Vec::new(),
        open_threads: 0,
        closes: Vec::new(),
        merged_as: None,
        commits: Vec::new(),
        commit_count: 0,
        files: 0,
        added: 0,
        removed: 0,
        changed_at: DateTime::from_timestamp(1_798_000_000, 0).unwrap(),
    }
}

fn ready(proven: Proven, may_merge: bool) -> Stands {
    Stands::Ready { proven, may_merge }
}

#[test]
fn a_pr_that_is_over_says_so_whatever_its_checks_do() {
    let going = checks(&[(Outcome::Runs, 2), (Outcome::Failed, 1)]);
    for (state, stands) in [
        (PrState::Merged, Stands::Merged),
        (PrState::Closed, Stands::Closed),
        (PrState::Queued, Stands::Queued),
    ] {
        let pr = Pr {
            state,
            joins: Joins::Unknown,
            gate: Gate::Unknown,
            checks: going.clone(),
            ..pr()
        };
        assert_eq!(pr.stands(), stands);
    }
}

#[test]
fn what_needs_a_person_first_is_said_first() {
    let mut pr = Pr {
        joins: Joins::Conflicts,
        gate: Gate::Unknown,
        review: Review::ChangesRequested,
        asked_by: vec!["maria".to_owned()],
        is_draft: true,
        checks: vec![
            check("test", Outcome::Failed),
            check("build", Outcome::NotRun),
            check("golden", Outcome::Runs),
        ],
        ..pr()
    };
    assert_eq!(pr.stands(), Stands::Conflicts);
    pr.joins = Joins::Unknown;
    assert_eq!(pr.stands(), Stands::Failed(vec!["test".to_owned()]));
    pr.checks.remove(0);
    assert_eq!(pr.stands(), Stands::NotRun(vec!["build".to_owned()]));
    pr.checks.remove(0);
    assert_eq!(pr.stands(), Stands::ChangesAsked(vec!["maria".to_owned()]));
    pr.review = Review::Awaited;
    assert_eq!(pr.stands(), Stands::Checking { done: 0, all: 1 });
    pr.checks.clear();
    assert_eq!(pr.stands(), Stands::NotSaidYet);
    pr.joins = Joins::Yes;
    pr.gate = Gate::Blocked;
    assert_eq!(pr.stands(), Stands::Draft);
    pr.is_draft = false;
    pr.gate = Gate::Behind;
    assert_eq!(pr.stands(), Stands::Behind);
    pr.gate = Gate::Blocked;
    assert_eq!(pr.stands(), Stands::AwaitsReview);
    pr.review = Review::Approved;
    assert_eq!(pr.stands(), Stands::Held);
    pr.gate = Gate::Open;
    assert_eq!(pr.stands(), ready(Proven::Nothing, true));
}

#[test]
fn skipped_checks_are_not_counted_and_the_ended_ones_are() {
    let checks = checks(&[
        (Outcome::Passed, 2),
        (Outcome::Cancelled, 1),
        (Outcome::Runs, 1),
        (Outcome::Waits, 3),
        (Outcome::Skipped, 4),
    ]);
    let tally = Tally::of(&checks);
    assert_eq!((tally.done(), tally.all()), (3, 7));
    let pr = Pr { checks, ..pr() };
    assert_eq!(pr.stands(), Stands::Checking { done: 3, all: 7 });
}

#[test]
fn everything_passed_is_said_only_when_everything_passed() {
    let odd = Outcome::Unknown("PAUSED".to_owned());
    for (such, gate, stands) in [
        (
            vec![(Outcome::Passed, 5)],
            Gate::Open,
            ready(Proven::All, true),
        ),
        (
            vec![(Outcome::Passed, 5), (Outcome::Skipped, 1)],
            Gate::Open,
            ready(Proven::All, true),
        ),
        (
            vec![(Outcome::Passed, 5), (Outcome::Cancelled, 2)],
            Gate::Open,
            ready(
                Proven::Cancelled {
                    passed: 5,
                    cancelled: 2,
                },
                true,
            ),
        ),
        (
            vec![(Outcome::Passed, 5), (Outcome::Cancelled, 2)],
            Gate::OpenWithFailures,
            ready(
                Proven::Cancelled {
                    passed: 5,
                    cancelled: 2,
                },
                false,
            ),
        ),
        (
            vec![(Outcome::Passed, 5), (odd, 1)],
            Gate::Open,
            ready(Proven::Partly { passed: 5, all: 6 }, true),
        ),
        (
            vec![(Outcome::Passed, 5), (Outcome::NeedsAPerson, 1)],
            Gate::Blocked,
            Stands::Held,
        ),
        (
            vec![(Outcome::Passed, 5)],
            Gate::OpenWithFailures,
            Stands::NotSaidYet,
        ),
        (
            vec![(Outcome::Skipped, 2)],
            Gate::Open,
            ready(Proven::Nothing, true),
        ),
    ] {
        let checks = checks(&such);
        let pr = Pr {
            checks,
            gate,
            ..pr()
        };
        assert_eq!(pr.stands(), stands, "{such:?} {gate:?}");
    }
}

#[test]
fn a_snapshot_survives_the_database() {
    let kept = Pr {
        checks: checks(&[
            (Outcome::Passed, 1),
            (Outcome::Unknown("PAUSED".to_owned()), 1),
        ]),
        ..pr()
    };
    let told = serde_json::to_string(&kept).unwrap();
    assert!(told.contains("\"github\""));
    assert_eq!(serde_json::from_str::<Pr>(&told).unwrap(), kept);
}
