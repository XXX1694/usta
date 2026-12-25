use std::sync::Arc;

use ade_core::{ProjectId, QueueDraft, QueueRules, time};
use ade_words::{Tongue, said_in};
use chrono::TimeDelta;

use super::*;

fn task(step: QueueStep, reason: Option<QueueReason>) -> QueuedTask {
    let draft = QueueDraft::new(ProjectId::new(), "Trip export");
    let mut task = QueuedTask::new(draft, 0, time::now());
    (task.step, task.reason) = (step, reason);
    task
}

fn plan(five_hour: u8, weekly: u8) -> PlanUsage {
    let resets = Some(time::now() + TimeDelta::hours(2));
    PlanUsage {
        five_hour_percent: Some(five_hour),
        weekly_percent: Some(weekly),
        five_hour_resets_at: resets,
        weekly_resets_at: resets,
    }
}

fn head(rules: QueueRules, tasks: &[QueuedTask], plan: Option<PlanUsage>) -> Head {
    let mut queued = Queued::with(rules);
    for task in tasks {
        queued.takes(Arc::new(task.clone()));
    }
    Head::of(&queued, plan, time::now())
}

#[test]
fn an_ordinary_queue_tells_the_window_that_is_nearer_to_the_reserve() {
    let waits = [task(QueueStep::Waiting, Some(QueueReason::Places))];
    let near = head(QueueRules::default(), &waits, Some(plan(41, 12)));
    assert_eq!(near.stands, Stands::Usual);
    let told = |head: &Head, tongue| said_in(tongue, || head.told(time::now()));
    assert_eq!(
        told(&near, Tongue::English),
        "41% of the 5-hour limit used. The queue stops at 80%."
    );
    assert_eq!(
        told(&near, Tongue::Russian),
        "Израсходовано 41\u{a0}% пятичасового лимита. Очередь остановится на 80\u{a0}%."
    );
    let week = head(QueueRules::default(), &waits, Some(plan(10, 60)));
    assert!(told(&week, Tongue::English).starts_with("60% of the weekly limit"));
    assert!(near.act().is_none() && near.shows_a_bar());
}

#[test]
fn a_plan_nobody_has_told_yet_shows_no_bar() {
    let waits = [task(QueueStep::Waiting, None)];
    let head = head(QueueRules::default(), &waits, None);
    assert_eq!(head.stands, Stands::NotKnownYet);
    assert!(!head.shows_a_bar());
}

#[test]
fn the_most_important_line_wins_and_offers_what_to_do() {
    let now = time::now();
    let paused = QueueRules {
        paused: true,
        ..QueueRules::default()
    };
    let by_a_trouble = QueueRules {
        why: Some(Cause::Crashed { code: 1 }),
        ..paused.clone()
    };
    let spends = QueueRules {
        spends_until: Some(now + TimeDelta::hours(1)),
        ..QueueRules::default()
    };
    let works = task(QueueStep::Working, None);
    let kept = task(QueueStep::Waiting, Some(QueueReason::Reserve));
    let mut limited = task(QueueStep::Limited, Some(QueueReason::FiveHour));
    limited.continue_at = Some(now + TimeDelta::hours(3));
    let down = task(QueueStep::Waiting, Some(QueueReason::HostWasDown));
    let on_battery = task(QueueStep::Waiting, Some(QueueReason::Battery));
    let too_many = task(QueueStep::Waiting, Some(QueueReason::AskedMany));
    let asked = task(QueueStep::Asked, Some(QueueReason::Question));
    let usual = QueueRules::default;
    let resume = Some(QueueDo::Resume);
    for (rules, tasks, stands, wants) in [
        (
            paused.clone(),
            vec![down],
            Stands::HostWasDown,
            resume.clone(),
        ),
        (
            by_a_trouble,
            vec![kept.clone()],
            Stands::Trouble(Cause::Crashed { code: 1 }),
            resume.clone(),
        ),
        (paused, vec![works], Stands::Paused { finish: 1 }, resume),
        (
            usual(),
            vec![limited.clone(), kept.clone()],
            Stands::Limit(limited.continue_at),
            None,
        ),
        (
            spends.clone(),
            vec![],
            Stands::Spends(now + TimeDelta::hours(1)),
            Some(QueueDo::KeepReserve),
        ),
        (usual(), vec![on_battery], Stands::Battery, None),
        (usual(), vec![too_many, asked], Stands::AskedMany(1), None),
    ] {
        let head = head(rules, &tasks, Some(plan(80, 20)));
        assert_eq!(head.stands, stands);
        assert_eq!(head.act().map(|act| act.wants), wants, "{stands:?}");
    }
    let reserve = head(usual(), &[kept], Some(plan(80, 20)));
    assert!(matches!(reserve.stands, Stands::Reserve(Some(_))));
    let act = reserve.act().unwrap();
    assert!(act.wants == QueueDo::SpendReserve && act.is_offered);
    let told = said_in(Tongue::English, || reserve.told(now));
    assert!(told.starts_with("80% used. The last 20% are yours, the queue goes on at "));
}

#[test]
fn a_window_that_has_passed_its_reset_is_empty_again() {
    let mut old = plan(90, 0);
    old.five_hour_resets_at = Some(time::now() - TimeDelta::minutes(1));
    let head = head(QueueRules::default(), &[], Some(old));
    assert_eq!(head.bar.map(|bar| bar.used), Some(0));
}

#[test]
fn a_project_nobody_opened_claude_in_is_named_over_the_queue() {
    let harbor = ade_core::ProjectId::new();
    let unopened = || Some((harbor, "harbor_app".to_owned()));
    let usual = head(QueueRules::default(), &[], Some(plan(10, 10)));
    assert_eq!(usual.clone().beside_an_unopened(None), usual);
    let named = usual.beside_an_unopened(unopened());
    assert_eq!(named.opens(), Some(harbor));
    assert!(named.is_bright() && named.has_a_line_over() && !named.shows_a_bar());
    let told = said_in(Tongue::Russian, || named.told(time::now()));
    assert!(
        told.starts_with("В harbor_app Claude ещё не открывали."),
        "{told}"
    );
    let paused = QueueRules {
        paused: true,
        ..QueueRules::default()
    };
    let paused = head(paused, &[], None).beside_an_unopened(unopened());
    assert_eq!(paused.opens(), None, "a pause is told first");
}
