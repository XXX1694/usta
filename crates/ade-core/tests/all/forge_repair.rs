use ade_core::forge::{
    AgentIs, Check, Fell, Gate, Here, Joins, Outcome, Pr, PrState, Repair, Repo, Review, Step, Try,
    Wait, WhyOff,
};
use ade_core::{Store, TaskSession, time};
use chrono::DateTime;

const LOG: &str = "Expected: 100\nActual: 99\nran for 12 s";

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

fn pr(head: &str, outcomes: &[Outcome]) -> Pr {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    let named = |(number, outcome): (usize, &Outcome)| match number {
        0 => check("test", outcome.clone()),
        _ => check(&format!("other-{number}"), outcome.clone()),
    };
    Pr {
        url: id.page(),
        id,
        title: "Uneven splits".to_owned(),
        state: PrState::Open,
        is_draft: false,
        head: head.to_owned(),
        branch: "feature/uneven-splits".to_owned(),
        base: "main".to_owned(),
        from_a_fork: false,
        joins: Joins::Yes,
        gate: Gate::Open,
        held_by: None,
        review: Review::NotNeeded,
        asked_by: Vec::new(),
        checks: outcomes.iter().enumerate().map(named).collect(),
        open_threads: 0,
        closes: Vec::new(),
        merged_as: None,
        commits: Vec::new(),
        commit_count: 1,
        files: 1,
        added: 1,
        removed: 1,
        changed_at: time::now(),
    }
}

fn red(head: &str) -> Pr {
    pr(head, &[Outcome::Failed, Outcome::Passed])
}

fn fell(log: &str) -> Vec<Fell> {
    let failed = check("test", Outcome::Failed);
    Fell::of(&failed, log).into_iter().collect()
}

fn at(head: &str) -> Here<'_> {
    Here {
        head,
        is_sent: true,
        agent: AgentIs::AtRest,
        may_it_hear: true,
        lacks_a_log: false,
        does_a_person_work: false,
        plan_rests_until: None,
    }
}

fn repair() -> Repair {
    Repair::of(red("a").id)
}

fn sent(repair: &Repair, head: &str, log: &str) -> Try {
    match repair.next(&red(head), &fell(log), &at(head)) {
        Step::Sends(made) => made,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_failed_check_is_sent_once_for_a_commit() {
    let mut repair = repair();
    let made = sent(&repair, "a", LOG);
    assert_eq!((made.head.as_str(), made.fell.len()), ("a", 1));
    repair.takes(made);
    assert_eq!(repair.next(&red("a"), &fell(LOG), &at("a")), Step::Rests);
    let later = fell("something else entirely");
    assert_eq!(repair.next(&red("a"), &later, &at("a")), Step::Rests);
}

#[test]
fn nothing_is_sent_before_all_of_it_is_true() {
    let repair = repair();
    let rests = |pr: &Pr, fell: &[Fell], here: &Here| {
        assert_eq!(repair.next(pr, fell, here), Step::Rests, "{here:?}");
    };
    rests(
        &pr("a", &[Outcome::Failed, Outcome::Runs]),
        &fell(LOG),
        &at("a"),
    );
    rests(&red("a"), &fell(" \n"), &at("a"));
    rests(&red("a"), &fell(LOG), &at("b"));
    for quiet in [Outcome::Cancelled, Outcome::NotRun, Outcome::NeedsAPerson] {
        rests(&pr("a", &[quiet]), &[], &at("a"));
    }
    let forked = Pr {
        from_a_fork: true,
        ..red("a")
    };
    rests(&forked, &fell(LOG), &at("a"));
    let merged = Pr {
        state: PrState::Merged,
        ..red("a")
    };
    rests(&merged, &fell(LOG), &at("a"));
    let another = Pr {
        id: Repo::at("git@github.com:harbor/app.git").unwrap().pr(43),
        ..red("a")
    };
    rests(&another, &fell(LOG), &at("a"));
    let busy = Here {
        agent: AgentIs::AtWork,
        may_it_hear: false,
        ..at("a")
    };
    rests(&red("a"), &fell(LOG), &busy);
}

#[test]
fn it_waits_for_the_person_and_for_the_plan() {
    let repair = repair();
    let until = DateTime::from_timestamp(1_798_000_000, 0).unwrap();
    let by_a_person = Here {
        does_a_person_work: true,
        plan_rests_until: Some(until),
        ..at("a")
    };
    let step = |here: &Here| repair.next(&red("a"), &fell(LOG), here);
    assert_eq!(step(&by_a_person), Step::Waits(Wait::PersonWorks));
    let limited = Here {
        does_a_person_work: false,
        ..by_a_person
    };
    assert_eq!(step(&limited), Step::Waits(Wait::Plan(until)));
    for (agent, wait) in [
        (AgentIs::Gone, Wait::NoAgent),
        (AgentIs::WaitingForYou, Wait::InTheChat),
        (AgentIs::Limited(until), Wait::Plan(until)),
    ] {
        let here = Here {
            agent,
            may_it_hear: false,
            ..at("a")
        };
        assert_eq!(step(&here), Step::Waits(wait), "{agent:?}");
    }
    let silent = Here {
        lacks_a_log: true,
        ..at("a")
    };
    let step = repair.next(&red("a"), &[], &silent);
    assert_eq!(step, Step::Waits(Wait::NoLog), "it says what it lacks");
}

#[test]
fn a_mend_that_was_not_pushed_waits_for_the_push() {
    let mut repair = repair();
    repair.takes(sent(&repair, "a", LOG));
    let only_here = Here {
        is_sent: false,
        ..at("b")
    };
    let step = |here: &Here| repair.next(&red("a"), &fell(LOG), here);
    assert_eq!(step(&only_here), Step::Waits(Wait::NotPushed));
    assert_eq!(step(&at("b")), Step::Rests, "GitHub has not seen it yet");
    let at_work = Here {
        agent: AgentIs::AtWork,
        ..only_here
    };
    assert_eq!(repair.next(&red("a"), &fell(LOG), &at_work), Step::Rests);
}

#[test]
fn after_the_message_it_is_told_who_holds_the_repair() {
    let mut repair = repair();
    repair.takes(sent(&repair, "a", LOG));
    let until = DateTime::from_timestamp(1_798_000_000, 0).unwrap();
    for (agent, wanted) in [
        (AgentIs::AtWork, Step::Rests),
        (AgentIs::Answered, Step::Stops(WhyOff::NoCommit)),
        (AgentIs::Gone, Step::Waits(Wait::NoAgent)),
        (AgentIs::WaitingForYou, Step::Waits(Wait::InTheChat)),
        (AgentIs::Limited(until), Step::Waits(Wait::Plan(until))),
    ] {
        let here = Here { agent, ..at("a") };
        assert_eq!(
            repair.next(&red("a"), &fell(LOG), &here),
            wanted,
            "{agent:?}"
        );
    }
}

#[test]
fn whoever_asks_again_after_no_commit_gets_one_more_message_for_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let session = TaskSession::new("Splits", "prompt", "/work");
    let mut repair = repair();
    let first = repair.key("a");
    repair.takes(sent(&repair, "a", LOG));
    repair.why_off = Some(WhyOff::NoCommit);
    repair.is_asked_for_again();
    let second = repair.key("a");
    assert_ne!(
        first, second,
        "the queue would take it for the same message"
    );
    repair.takes(sent(&repair, "a", LOG));
    assert_eq!(repair.next(&red("a"), &fell(LOG), &at("a")), Step::Rests);
    let keys: Vec<String> = repair.keys().map(|(key, _)| key).collect();
    assert_eq!(keys, [first, second]);

    let store = Store::open(&path).unwrap();
    store.upsert_session(&session).unwrap();
    store.keep_repair(session.id, &repair, time::now()).unwrap();
    assert_eq!(store.repairs().unwrap()[&session.id], repair);
}

#[test]
fn the_same_error_twice_ends_it_early() {
    let mut repair = repair();
    repair.takes(sent(&repair, "a", LOG));
    let again = fell("Expected: 100\nActual: 98\nran for 7 s");
    let step = repair.next(&red("b"), &again, &at("b"));
    assert_eq!(step, Step::Stops(WhyOff::SameError));
}

#[test]
fn three_tries_end_it() {
    let mut repair = repair();
    for (head, log) in [("a", "one"), ("b", "two"), ("c", "three")] {
        repair.takes(sent(&repair, head, log));
    }
    let step = repair.next(&red("d"), &fell("four"), &at("d"));
    assert_eq!(step, Step::Stops(WhyOff::ThreeTries));
    repair.why_off = Some(WhyOff::ThreeTries);
    assert_eq!(repair.next(&red("e"), &fell("five"), &at("e")), Step::Rests);
}

#[test]
fn whoever_asks_again_gets_three_new_tries_and_no_second_message_for_a_commit() {
    let mut repair = repair();
    for (head, log) in [("a", "one"), ("b", "two"), ("c", "three")] {
        repair.takes(sent(&repair, head, log));
    }
    repair.why_off = Some(WhyOff::Person);
    repair.is_asked_for_again();
    assert_eq!((repair.counted, repair.why_off), (3, None));
    repair.why_off = Some(WhyOff::ThreeTries);
    repair.is_asked_for_again();
    assert_eq!((repair.counted, repair.why_off), (0, None));
    assert_eq!(
        repair.next(&red("c"), &fell("three"), &at("c")),
        Step::Rests
    );
    assert_eq!(sent(&repair, "d", "three").head, "d");
}

#[test]
fn green_checks_end_the_count_and_not_the_watch() {
    let mut repair = repair();
    let green = |head: &str| pr(head, &[Outcome::Passed, Outcome::Skipped]);
    assert_eq!(repair.next(&green("a"), &[], &at("a")), Step::Rests);
    for (head, log) in [("a", "one"), ("b", "two")] {
        repair.takes(sent(&repair, head, log));
    }
    assert_eq!(repair.next(&green("c"), &[], &at("c")), Step::Mended(2));
    repair.begins_anew();
    assert_eq!(repair.next(&green("c"), &[], &at("c")), Step::Rests);
    assert_eq!(
        sent(&repair, "d", "two").head,
        "d",
        "an old error is new again"
    );
    assert_eq!(repair.next(&red("b"), &fell("six"), &at("b")), Step::Rests);
}

#[test]
fn what_was_sent_is_known_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let session = TaskSession::new("Splits", "prompt", "/work");
    let mut repair = repair();
    {
        let store = Store::open(&path).unwrap();
        store.upsert_session(&session).unwrap();
        store.keep_repair(session.id, &repair, time::now()).unwrap();
        for (head, log) in [("a", "one"), ("b", "two")] {
            repair.takes(sent(&repair, head, log));
            store.keep_repair(session.id, &repair, time::now()).unwrap();
        }
        repair.begins_anew();
        repair.why_off = Some(WhyOff::Person);
        store.keep_repair(session.id, &repair, time::now()).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(store.repairs().unwrap()[&session.id], repair);
    store.delete_session(session.id).unwrap();
    assert!(store.repairs().unwrap().is_empty());
}
