mod drafts;
mod drawn;
mod interrupted;
mod routines;
mod sharing;

use std::collections::HashSet;

use chrono::{DateTime, Utc};

use super::*;
use crate::ids::{ProjectId, SessionId};
use crate::time;
use crate::trouble::{Cause, Limit};

fn waiting() -> QueuedTask {
    let draft = QueueDraft::new(ProjectId::new(), "Fix the rounding");
    QueuedTask::new(draft, 0, time::now())
}

fn in_step(step: QueueStep) -> QueuedTask {
    let mut task = waiting();
    let has_begun = !matches!(
        step,
        QueueStep::Waiting | QueueStep::Preparing | QueueStep::Starting
    );
    task.step = step;
    task.session_id = Some(SessionId::new());
    task.started_at = has_begun.then(time::now);
    task
}

fn every_news(at: DateTime<Utc>) -> Vec<(&'static str, QueueNews)> {
    let crashed = Cause::Crashed { code: 1 };
    let limit = |limit| QueueNews::LimitReached {
        limit,
        continue_at: at,
    };
    let ended = |has_checks| QueueNews::TurnEnded {
        has_checks,
        asks_in_words: false,
    };
    vec![
        ("must wait", QueueNews::MustWait(QueueReason::Places)),
        ("begins", QueueNews::Begins(SessionId::new())),
        ("never begins", QueueNews::WillNeverBegin),
        ("ready", QueueNews::IsReady),
        ("not ready", QueueNews::IsNotReady(QueueReason::NoSpace)),
        ("heard", QueueNews::Heard),
        ("not heard", QueueNews::NotHeard),
        ("asks", QueueNews::Asks(QueueReason::Permission)),
        ("interrupted", QueueNews::Interrupted),
        ("answered", QueueNews::Answered),
        ("limit", limit(Limit::Weekly)),
        ("spend", limit(Limit::Spend)),
        ("reserve", QueueNews::ReserveReached { continue_at: None }),
        ("until", QueueNews::WaitsUntil(at)),
        ("put aside", QueueNews::IsPutAside),
        ("goes on alive", QueueNews::GoesOn { agent_lives: true }),
        ("goes on anew", QueueNews::GoesOn { agent_lives: false }),
        ("ended", ended(false)),
        ("ended to check", ended(true)),
        ("sent back", QueueNews::SentBack),
        (
            "passed",
            QueueNews::Passed {
                asks_in_words: true,
            },
        ),
        (
            "did not pass",
            QueueNews::DidNotPass("make test".to_owned()),
        ),
        ("did not run", QueueNews::ChecksDidNotRun("make".to_owned())),
        ("crashed", QueueNews::Fell(crashed)),
        ("offline", QueueNews::Fell(Cause::Offline)),
        ("signed out", QueueNews::Fell(Cause::SignedOut)),
        ("too long", QueueNews::Fell(Cause::ContextFull)),
        ("stopped", QueueNews::StoppedBy(QueueReason::Person)),
    ]
}

const MOVES: [(QueueStep, &[(&str, QueueStep)]); 11] = {
    use QueueStep::{
        Asked, Checking, Done, Failed, Limited, Preparing, Skipped, Starting, Stopped, Waiting,
        Working,
    };
    [
        (
            Waiting,
            &[
                ("must wait", Waiting),
                ("begins", Preparing),
                ("never begins", Skipped),
                ("stopped", Stopped),
            ],
        ),
        (
            Preparing,
            &[
                ("ready", Starting),
                ("not ready", Failed),
                ("stopped", Stopped),
            ],
        ),
        (
            Starting,
            &[
                ("not ready", Failed),
                ("heard", Working),
                ("not heard", Failed),
                ("asks", Asked),
                ("crashed", Starting),
                ("offline", Limited),
                ("signed out", Asked),
                ("too long", Failed),
                ("stopped", Stopped),
            ],
        ),
        (
            Working,
            &[
                ("heard", Working),
                ("asks", Asked),
                ("interrupted", Asked),
                ("limit", Limited),
                ("spend", Failed),
                ("reserve", Limited),
                ("put aside", Limited),
                ("ended", Done),
                ("ended to check", Checking),
                ("crashed", Starting),
                ("offline", Limited),
                ("signed out", Asked),
                ("too long", Failed),
                ("stopped", Stopped),
            ],
        ),
        (
            Asked,
            &[
                ("heard", Working),
                ("asks", Asked),
                ("interrupted", Asked),
                ("answered", Working),
                ("limit", Limited),
                ("spend", Failed),
                ("put aside", Limited),
                ("ended", Done),
                ("ended to check", Checking),
                ("crashed", Starting),
                ("offline", Limited),
                ("signed out", Asked),
                ("too long", Failed),
                ("stopped", Stopped),
            ],
        ),
        (
            Limited,
            &[
                ("heard", Working),
                ("until", Limited),
                ("goes on alive", Working),
                ("goes on anew", Starting),
                ("crashed", Limited),
                ("stopped", Stopped),
            ],
        ),
        (
            Checking,
            &[
                ("heard", Working),
                ("interrupted", Asked),
                ("put aside", Limited),
                ("sent back", Working),
                ("passed", Done),
                ("did not pass", Failed),
                ("did not run", Failed),
                ("crashed", Starting),
                ("stopped", Stopped),
            ],
        ),
        (Done, &[]),
        (Failed, &[]),
        (Stopped, &[]),
        (Skipped, &[]),
    ]
};

#[test]
fn a_task_moves_as_the_contract_says_and_in_no_other_way() {
    let at = time::now();
    for (step, moves) in MOVES {
        let task = in_step(step);
        let mut met = Vec::new();
        for (name, news) in every_news(at) {
            match task.meets(news, at) {
                Ok(moved) => met.push((name, moved.task.step)),
                Err(refused) => assert_eq!(refused.step, step),
            }
        }
        assert_eq!(met, moves, "{step:?}");
    }
    let named: Vec<QueueStep> = MOVES.iter().map(|(step, _)| *step).collect();
    assert_eq!(named, QueueStep::ALL);
}

#[test]
fn a_copy_is_held_until_somebody_has_looked_at_its_task() {
    for step in QueueStep::ALL {
        let mut task = in_step(step);
        assert!(task.holds_its_copy(), "{step:?}");
        task.seen_at = Some(time::now());
        assert_eq!(task.holds_its_copy(), !step.is_over(), "{step:?}");
    }
}

struct Dice(u64);

impl Dice {
    fn throws(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % sides
    }
}

#[test]
fn whatever_happens_nothing_is_sent_twice_and_an_end_is_an_end() {
    for seed in 0..3_000 {
        let mut dice = Dice(seed);
        let mut task = waiting();
        let (mut keys, mut mends) = (HashSet::new(), 0);
        for _ in 0..120 {
            let mut news = every_news(time::now());
            let (name, news) = news.swap_remove(dice.throws(news.len()));
            let Ok(moved) = task.meets(news, time::now()) else {
                continue;
            };
            assert!(!task.step.is_over(), "{name} moved what is over");
            if let Some(why) = moved.sends {
                mends += usize::from(why == SendWhy::Mend);
                let key = moved.task.send_key(why).unwrap();
                assert!(keys.insert(key.clone()), "{key} twice, seed {seed}");
            }
            task = moved.task;
            let reason = task.reason.as_ref();
            assert!(
                reason.is_none_or(|reason| reason.may_be_given(task.step)),
                "{name}: {task:?}"
            );
            assert_eq!(task.ended_at.is_some(), task.step.is_over());
            assert!(task.resets <= MOST_RESETS && task.stops <= MOST_RESETS + 1);
            assert!(task.continue_at.is_none() || task.step == QueueStep::Limited);
        }
        assert!(mends <= 1, "{mends} continuations after failures");
    }
}

#[test]
fn the_second_failure_ends_the_task_and_says_why() {
    let at = time::now();
    let first = in_step(QueueStep::Working).meets(QueueNews::Fell(Cause::Cut), at);
    let first = first.unwrap();
    assert_eq!(first.sends, Some(SendWhy::Mend));
    assert_eq!(first.task.step, QueueStep::Starting);
    let went_on = first.task.meets(QueueNews::Heard, at).unwrap().task;
    let killed = Cause::Killed { signal: Some(9) };
    let second = went_on.meets(QueueNews::Fell(killed.clone()), at).unwrap();
    assert_eq!(second.sends, None);
    assert_eq!(second.task.step, QueueStep::Stopped);
    assert_eq!(second.task.reason, Some(QueueReason::CrashAgain(killed)));
}

#[test]
fn a_conversation_that_is_gone_is_begun_anew_within_the_same_try() {
    let at = time::now();
    let mended = in_step(QueueStep::Working)
        .meets(QueueNews::Fell(Cause::Cut), at)
        .unwrap()
        .task;
    let anew = mended
        .meets(QueueNews::Fell(Cause::ConversationGone), at)
        .unwrap();
    assert_eq!((&anew.task, anew.sends), (&mended, None));
}

#[test]
fn a_trouble_of_the_account_pauses_everybody_and_loses_nobody() {
    let at = time::now();
    for cause in [Cause::SignInExpired, Cause::SignedOut, Cause::KeyRefused] {
        let news = QueueNews::Fell(cause.clone());
        let moved = in_step(QueueStep::Working).meets(news, at).unwrap();
        assert_eq!(moved.pauses, Some(cause));
        assert_eq!(moved.task.reason, Some(QueueReason::SignIn));
        assert!(!moved.task.step.is_over());
    }
    let billing = QueueNews::Fell(Cause::Billing);
    let moved = in_step(QueueStep::Working).meets(billing, at).unwrap();
    assert_eq!(moved.pauses, Some(Cause::Billing));
    assert_eq!(moved.task.step, QueueStep::Failed);
    let too_long = QueueNews::Fell(Cause::ContextFull);
    let moved = in_step(QueueStep::Working).meets(too_long, at).unwrap();
    assert_eq!(moved.pauses, None, "it is about this task only");
}

#[test]
fn trust_answered_before_the_first_word_leads_back_to_the_start() {
    let at = time::now();
    let asked = in_step(QueueStep::Starting).meets(QueueNews::Asks(QueueReason::Trust), at);
    let answered = asked.unwrap().task.meets(QueueNews::Answered, at).unwrap();
    assert_eq!(answered.task.step, QueueStep::Starting);
    let limit = QueueNews::Fell(Cause::Limit(Limit::FiveHour));
    let refused = in_step(QueueStep::Working).meets(limit, at);
    assert!(refused.is_err(), "a limit comes with its time");
}

#[test]
fn the_seventh_limit_ends_the_task() {
    let at = time::now();
    let mut task = in_step(QueueStep::Working);
    for stop in 1..=MOST_RESETS {
        let limit = QueueNews::LimitReached {
            limit: Limit::FiveHour,
            continue_at: at,
        };
        let limited = task.meets(limit, at).unwrap().task;
        assert_eq!((limited.step, limited.stops), (QueueStep::Limited, stop));
        let goes_on = QueueNews::GoesOn { agent_lives: true };
        task = limited.meets(goes_on, at).unwrap().task;
    }
    let reserve = QueueNews::ReserveReached { continue_at: None };
    let ended = task.meets(reserve, at).unwrap().task;
    assert_eq!(ended.step, QueueStep::Stopped);
    assert_eq!(ended.reason, Some(QueueReason::LimitAgain));
}

#[test]
fn a_network_and_a_server_are_waited_for_and_cost_the_one_continuation() {
    let at = time::now();
    for (cause, minutes) in [
        (Cause::Offline, 0),
        (Cause::ServerFault, 5),
        (Cause::Overloaded, 5),
    ] {
        let fell = |task: &QueuedTask| task.meets(QueueNews::Fell(cause.clone()), at).unwrap();
        let waits = fell(&in_step(QueueStep::Working));
        assert_eq!((waits.task.step, waits.sends), (QueueStep::Limited, None));
        assert!(waits.task.mended);
        let rests = waits.task.continue_at.unwrap() - at;
        assert_eq!(rests.num_minutes(), minutes, "{cause:?}");
        for agent_lives in [true, false] {
            let goes_on = QueueNews::GoesOn { agent_lives };
            let went_on = waits.task.meets(goes_on, at).unwrap();
            assert_eq!(went_on.sends, Some(SendWhy::Mend));
            assert_eq!(went_on.task.resets, 0, "it was no limit");
            let again = fell(&went_on.task).task;
            assert_eq!(again.step, QueueStep::Stopped);
            assert_eq!(again.reason, Some(QueueReason::CrashAgain(cause.clone())));
        }
    }
}

#[test]
fn who_was_put_aside_by_the_person_did_not_fall() {
    let at = time::now();
    let mut task = in_step(QueueStep::Working);
    task.mended = true;
    let aside = task.meets(QueueNews::IsPutAside, at).unwrap().task;
    assert_eq!(aside.reason, Some(QueueReason::Paused));
    let goes_on = QueueNews::GoesOn { agent_lives: false };
    let went_on = aside.meets(goes_on, at).unwrap();
    assert_eq!(went_on.sends, Some(SendWhy::Reset));
    assert_eq!((went_on.task.resets, went_on.task.stops), (0, 1));
    assert_ne!(
        aside.send_key(SendWhy::Reset),
        task.send_key(SendWhy::Reset),
        "each time it is told anew"
    );
    let not_begun = QueuedTask {
        started_at: None,
        ..in_step(QueueStep::Starting)
    };
    assert!(not_begun.meets(QueueNews::IsPutAside, at).is_err());
}
