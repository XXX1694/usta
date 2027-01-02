use ade_core::forge::{Check, Gate, Joins, MendStand, Mending, Outcome, PrState, Review};
use ade_words::{Tongue, said_in};
use chrono::TimeDelta;

use super::*;

fn noon() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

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

fn pr(checks: &[(&str, Outcome)]) -> Pr {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    let checks = checks.iter().cloned();
    Pr {
        url: id.page(),
        id,
        title: "Uneven splits".to_owned(),
        state: PrState::Open,
        is_draft: false,
        head: "1a2b3c4d5e6f".to_owned(),
        branch: "feature/splits".to_owned(),
        base: "main".to_owned(),
        from_a_fork: false,
        joins: Joins::Yes,
        gate: Gate::Open,
        held_by: None,
        review: Review::NotNeeded,
        asked_by: Vec::new(),
        checks: checks.map(|(name, outcome)| check(name, outcome)).collect(),
        open_threads: 0,
        closes: Vec::new(),
        merged_as: None,
        commits: Vec::new(),
        commit_count: 3,
        files: 8,
        added: 99,
        removed: 10,
        changed_at: noon(),
    }
}

fn followed(pr: Pr) -> Followed {
    Followed {
        read_at: Some(noon()),
        ..with(Some(pr), None)
    }
}

fn with(seen: Option<Pr>, lack: Option<Lack>) -> Followed {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    Followed {
        read_at: Some(noon() - TimeDelta::minutes(5)),
        seen,
        lack,
        ..Followed::found(&id, "feature/splits")
    }
}

fn line(followed: &Followed) -> PrLine {
    PrLine::of(followed, noon()).unwrap()
}

type Row = (Pr, PrSign, Option<PrStep>, &'static str, &'static str);

fn rows() -> Vec<Row> {
    let rests = Some(PrStep::Merge { rests: true });
    let merges = Some(PrStep::Merge { rests: false });
    let state = |state| Pr { state, ..pr(&[]) };
    let gate = |gate| Pr { gate, ..pr(&[]) };
    let asked = |people: &[&str]| Pr {
        review: Review::ChangesRequested,
        asked_by: people.iter().map(|who| (*who).to_owned()).collect(),
        ..pr(&[])
    };
    let passed = |name| (name, Outcome::Passed);
    vec![
        (
            state(PrState::Merged),
            PrSign::Passed,
            Some(PrStep::EndSession),
            "PR 42 merged",
            "PR 42 влит",
        ),
        (
            state(PrState::Closed),
            PrSign::NothingToFix,
            None,
            "PR 42 closed without merging",
            "PR 42 закрыт без слияния",
        ),
        (
            state(PrState::Queued),
            PrSign::Goes,
            None,
            "PR 42 waits in the merge queue",
            "PR 42 ждёт в очереди на слияние",
        ),
        (
            Pr {
                joins: Joins::Conflicts,
                ..pr(&[])
            },
            PrSign::NeedsYou,
            Some(PrStep::SeeConflicts),
            "PR 42 conflicts with main",
            "PR 42 в конфликте с main",
        ),
        (
            pr(&[("test", Outcome::Failed), passed("lint")]),
            PrSign::NeedsYou,
            Some(PrStep::SeeWhatFailed),
            "PR 42: test failed",
            "PR 42: не прошла проверка test",
        ),
        (
            pr(&[("test", Outcome::Failed), ("lint", Outcome::Failed)]),
            PrSign::NeedsYou,
            Some(PrStep::SeeWhatFailed),
            "PR 42: 2 checks failed",
            "PR 42: не прошли 2\u{a0}проверки",
        ),
        (
            pr(&[("test", Outcome::NotRun)]),
            PrSign::NothingToFix,
            Some(PrStep::RunAgain),
            "PR 42, GitHub did not run test",
            "PR 42, GitHub не запустил test",
        ),
        (
            asked(&["maria"]),
            PrSign::NeedsYou,
            Some(PrStep::SeeComments),
            "PR 42, maria asks for changes",
            "PR 42, maria просит правок",
        ),
        (
            asked(&["maria", "devon"]),
            PrSign::NeedsYou,
            Some(PrStep::SeeComments),
            "PR 42, changes are asked for",
            "PR 42, просят правок",
        ),
        (
            pr(&[
                passed("lint"),
                ("test", Outcome::Runs),
                ("golden", Outcome::Waits),
            ]),
            PrSign::Goes,
            rests,
            "PR 42, checks: 1 of 3",
            "PR 42, проверки: 1 из 3",
        ),
        (
            gate(Gate::Unknown),
            PrSign::Goes,
            rests,
            "PR 42, GitHub is still checking",
            "PR 42, GitHub ещё проверяет",
        ),
        (
            Pr {
                is_draft: true,
                ..pr(&[])
            },
            PrSign::Goes,
            None,
            "PR 42 is a draft",
            "PR 42, черновик",
        ),
        (
            gate(Gate::Behind),
            PrSign::Goes,
            Some(PrStep::Get),
            "PR 42 is behind main",
            "PR 42 отстал от main",
        ),
        (
            Pr {
                review: Review::Awaited,
                ..pr(&[])
            },
            PrSign::Goes,
            None,
            "PR 42, waits for review",
            "PR 42, ждёт ревью",
        ),
        (
            gate(Gate::Blocked),
            PrSign::Goes,
            None,
            "PR 42, GitHub does not allow merging yet",
            "PR 42, GitHub пока не даёт влить",
        ),
        (
            pr(&[passed("test")]),
            PrSign::Passed,
            merges,
            "PR 42, all checks passed",
            "PR 42, все проверки прошли",
        ),
        (
            pr(&[]),
            PrSign::Ended,
            merges,
            "PR 42, no checks here",
            "PR 42, проверок здесь нет",
        ),
        (
            pr(&[passed("test"), ("build", Outcome::Cancelled)]),
            PrSign::Ended,
            merges,
            "PR 42, 1 passed, 1 cancelled",
            "PR 42, прошли 1, отменены 1",
        ),
        (
            pr(&[
                passed("test"),
                ("odd", Outcome::Unknown("PAUSED".to_owned())),
            ]),
            PrSign::Ended,
            merges,
            "PR 42, 1 of 2 checks passed",
            "PR 42, прошли 1 из 2",
        ),
    ]
}

#[test]
fn every_state_of_a_pr_has_one_line_one_sign_and_at_most_one_step() {
    for (pr, sign, step, english, russian) in rows() {
        let followed = followed(pr);
        let told = said_in(Tongue::English, || line(&followed));
        assert_eq!(told.line, english);
        assert_eq!((told.sign, told.step), (Some(sign), step), "{english}");
        assert_eq!((&told.as_of, told.is_dim()), (&None, false), "{english}");
        let told = said_in(Tongue::Russian, || line(&followed));
        assert_eq!(told.line, russian);
    }
}

#[test]
fn green_is_only_what_passed_whole_or_is_merged() {
    for (pr, sign, _, english, _) in rows() {
        let is_whole = !pr.checks.is_empty() && pr.failed().count() == 0;
        let is_whole = is_whole && pr.checks.iter().all(|it| it.outcome == Outcome::Passed);
        let may_be_green = is_whole || pr.state == PrState::Merged;
        assert_eq!(sign == PrSign::Passed, may_be_green, "{english}");
    }
}

#[test]
fn without_a_connection_the_last_sight_stands_grey_with_its_time() {
    let seen = pr(&[("test", Outcome::Passed)]);
    for lack in [Lack::Offline, Lack::TimedOut, Lack::Limited { until: None }] {
        let told = line(&with(Some(seen.clone()), Some(lack)));
        assert_eq!(told.line, say::pr::all_passed("PR 42"));
        assert!(told.is_dim() && told.under.is_some());
        assert_eq!(told.step, Some(PrStep::Merge { rests: true }));
    }
    let failed = pr(&[("test", Outcome::Failed)]);
    let told = line(&with(Some(failed), Some(Lack::Offline)));
    assert_eq!(told.step, Some(PrStep::SeeWhatFailed), "it was read before");
}

#[test]
fn what_is_missing_is_said_with_the_one_way_out() {
    let seen = Some(pr(&[("test", Outcome::Passed)]));
    let account = Some("anya".to_owned());
    for (lack, under, step) in [
        (Lack::NoProgram, None, PrStep::OpenPage),
        (
            Lack::NoSignIn,
            Some("Not signed in to GitHub, checks are not seen"),
            PrStep::SignIn,
        ),
        (
            Lack::SignInExpired,
            Some("The sign-in to GitHub has expired"),
            PrStep::SignInAgain,
        ),
        (
            Lack::NotSeen { account },
            Some("The account anya does not see this repository"),
            PrStep::OpenPage,
        ),
        (
            Lack::NotSeen { account: None },
            Some("Your account does not see this repository"),
            PrStep::OpenPage,
        ),
        (
            Lack::TooOld("x".to_owned()),
            Some("gh on this Mac is too old"),
            PrStep::OpenPage,
        ),
    ] {
        for seen in [None, seen.clone()] {
            let told = said_in(Tongue::English, || line(&with(seen, Some(lack.clone()))));
            assert_eq!(told.line, "PR 42 is open");
            assert_eq!(
                (told.under.as_deref(), told.step),
                (under, Some(step)),
                "{lack:?}"
            );
        }
    }
}

#[test]
fn a_merged_pr_stays_merged_whatever_is_missing() {
    let merged = Pr {
        state: PrState::Merged,
        ..pr(&[])
    };
    let told = line(&with(Some(merged), Some(Lack::NoSignIn)));
    assert_eq!(told.line, say::pr::merged("PR 42"));
    assert_eq!((told.under.as_ref(), told.is_dim()), (None, false));
    assert!(told.is_about(Some("1a2b3c4")));
    assert!(!told.is_about(Some("9f8e7d6")), "work went on after it");
    assert!(!told.is_about(None));
}

#[test]
fn a_merge_request_is_called_so() {
    let id = Repo::at("git@gitlab.com:harbor/app.git").unwrap().pr(7);
    let told = line(&Followed::found(&id, "feature/splits"));
    assert_eq!(told.line, say::pr::is_open(say::pr::name_on_gitlab(7)));
}

#[test]
fn a_pr_that_claude_mends_wears_the_sign_of_work() {
    let failed = pr(&[("test", Outcome::Failed)]);
    let (id, followed) = (failed.id.clone(), followed(failed));
    let mended = |stand: MendStand| {
        let mending = Mending {
            pr: id.clone(),
            head: None,
            stand,
        };
        line(&followed).mended_by(Some(&mending), noon())
    };
    let fixes = mended(MendStand::Fixes {
        nth: 1,
        checks: vec!["test".to_owned()],
    });
    assert_eq!(fixes.sign, Some(PrSign::Mends));
    assert_eq!(fixes.step, Some(PrStep::StopFixing));
    assert_ne!(mended(MendStand::Armed).sign, Some(PrSign::Mends));
}
