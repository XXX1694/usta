use ade_core::{ProjectId, QueueDraft, QueuedTask, Stage, TraceKind, TracePayload, time};
use chrono::TimeDelta;

use super::*;

fn session(title: &str, status: AgentStatus) -> Arc<TaskSession> {
    let mut session = TaskSession::new(title, "", "/work/shop");
    session.agent_status = status;
    Arc::new(session)
}

fn now_as(session: &Arc<TaskSession>, status: AgentStatus) -> BusEvent {
    let mut now = TaskSession::clone(session);
    now.agent_status = status;
    BusEvent::Session(Arc::new(now))
}

fn request(of: &TaskSession, number: &str, detail: &str, ago: i64) -> TraceEvent {
    let asks = TraceKind::Permission;
    let mut row = TraceEvent::new(of.id, Stage::Direct, "claude", asks, "");
    row.started_at -= TimeDelta::seconds(ago);
    row.with_payload(TracePayload::Permission {
        request_id: number.to_owned(),
        tool: "Bash".to_owned(),
        detail: detail.to_owned(),
        asked: None,
        decision: None,
        settled: None,
    })
}

fn answered(card: &TraceEvent) -> BusEvent {
    let TracePayload::Permission {
        request_id,
        tool,
        detail,
        ..
    } = card.payload.clone()
    else {
        unreachable!("a request was made");
    };
    let decided = TracePayload::Permission {
        request_id,
        tool,
        detail,
        asked: None,
        decision: Some(ade_core::PermissionDecision::AllowOnce),
        settled: None,
    };
    BusEvent::Trace(Arc::new(card.clone().with_payload(decided)))
}

fn told(known: &Known) -> Roll {
    known.roll(|_| false)
}

fn names(roll: &Roll) -> Vec<&str> {
    let waits = roll.waits.iter();
    waits.map(|waits| waits.session.title.as_str()).collect()
}

#[test]
fn nobody_is_on_the_roll_until_an_agent_works_or_waits() {
    let mut known = Known::default();
    assert!(!told(&known).says_something());
    let totals = session("Totals", AgentStatus::Idle);
    known.learns(&BusEvent::Session(Arc::clone(&totals)));
    assert!(!told(&known).says_something(), "it rests");
    known.learns(&now_as(&totals, AgentStatus::Working));
    assert_eq!((told(&known).works, told(&known).waiting()), (1, 0));
    known.learns(&now_as(&totals, AgentStatus::NeedsYou));
    let roll = told(&known);
    assert_eq!((roll.works, names(&roll)), (0, vec!["Totals"]));
    assert_eq!(roll.waits[0].card, None, "it asks in words");
    for over in [
        AgentStatus::ReadyForReview,
        AgentStatus::Done,
        AgentStatus::Failed,
        AgentStatus::GateFailed,
    ] {
        known.learns(&now_as(&totals, AgentStatus::Working));
        known.learns(&now_as(&totals, over));
        assert!(!told(&known).says_something(), "{over:?}");
    }
    assert!(known.has_nobody());
}

#[test]
fn a_card_makes_its_session_wait_and_the_answer_lets_it_work_again() {
    let mut known = Known::default();
    let totals = session("Totals", AgentStatus::Working);
    let other = session("Prices", AgentStatus::Working);
    known.learns(&BusEvent::Session(Arc::clone(&totals)));
    known.learns(&BusEvent::Session(Arc::clone(&other)));
    let card = request(&totals, "r1", "make harbour", 0);
    known.learns(&BusEvent::Trace(Arc::new(card.clone())));
    let roll = told(&known);
    assert_eq!((roll.works, names(&roll)), (1, vec!["Totals"]));
    assert_eq!(roll.cards().collect::<Vec<_>>(), ["r1"]);
    assert_eq!(roll.waits[0].card.as_deref(), Some(&card));
    known.learns(&answered(&card));
    let roll = told(&known);
    assert_eq!((roll.works, roll.waiting()), (2, 0));
}

#[test]
fn who_waits_longest_stands_first_and_only_six_are_told() {
    let mut known = Known::default();
    for number in 0..8_i64 {
        let asks = session(&format!("s{number}"), AgentStatus::NeedsYou);
        known.learns(&BusEvent::Session(Arc::clone(&asks)));
        let card = request(&asks, &format!("r{number}"), "make", number * 60);
        known.learns(&BusEvent::Trace(Arc::new(card)));
    }
    let roll = told(&known);
    assert_eq!(names(&roll), ["s7", "s6", "s5", "s4", "s3", "s2"]);
    assert_eq!((roll.more, roll.waiting()), (2, 8));
}

#[test]
fn the_first_card_of_a_session_is_the_one_that_is_told() {
    let mut known = Known::default();
    let totals = session("Totals", AgentStatus::NeedsYou);
    known.learns(&BusEvent::Session(Arc::clone(&totals)));
    for (number, ago) in [("late", 5), ("early", 50)] {
        let card = request(&totals, number, "make", ago);
        known.learns(&BusEvent::Trace(Arc::new(card)));
    }
    assert_eq!(told(&known).cards().collect::<Vec<_>>(), ["early"]);
}

#[test]
fn a_session_whose_agent_is_gone_neither_works_nor_waits() {
    let mut known = Known::default();
    let (works, asks) = (
        session("Totals", AgentStatus::Working),
        session("Prices", AgentStatus::NeedsYou),
    );
    known.learns(&BusEvent::Session(Arc::clone(&works)));
    known.learns(&BusEvent::Session(Arc::clone(&asks)));
    assert_eq!((told(&known).works, told(&known).waiting()), (1, 1));
    assert!(!known.roll(|_| true).says_something());
    let only = known.roll(|session| session == works.id);
    assert_eq!((only.works, names(&only)), (0, vec!["Prices"]));
}

#[test]
fn a_session_that_is_deleted_or_put_away_takes_its_card_along() {
    let mut known = Known::default();
    let totals = session("Totals", AgentStatus::NeedsYou);
    known.learns(&BusEvent::Session(Arc::clone(&totals)));
    let card = request(&totals, "r1", "make", 0);
    known.learns(&BusEvent::Trace(Arc::new(card)));
    assert_eq!(told(&known).waiting(), 1);
    let mut away = TaskSession::clone(&totals);
    away.archived = true;
    known.learns(&BusEvent::Session(Arc::new(away)));
    assert!(!told(&known).says_something(), "a card alone names nobody");
    known.learns(&BusEvent::SessionDeleted(totals.id));
    assert!(known.has_nobody());
}

#[test]
fn a_card_too_long_for_a_menu_comes_without_its_words() {
    let mut known = Known::default();
    let totals = session("Totals", AgentStatus::NeedsYou);
    known.learns(&BusEvent::Session(Arc::clone(&totals)));
    let long = request(&totals, "r1", &"x".repeat(LONGEST_CARD), 0);
    known.learns(&BusEvent::Trace(Arc::new(long)));
    let roll = told(&known);
    assert_eq!(names(&roll), ["Totals"]);
    assert_eq!(roll.waits[0].card, None);
    assert_eq!(roll.cards().count(), 0);
}

fn task_in(step: QueueStep, session: Option<&TaskSession>) -> QueuedTask {
    let draft = QueueDraft::new(ProjectId::new(), "Fix it");
    let mut task = QueuedTask::new(draft, 0, time::now());
    (task.step, task.session_id) = (step, session.map(|session| session.id));
    task
}

#[test]
fn a_task_of_the_queue_is_at_work_from_its_start_to_its_check_and_counts_once() {
    let now_in = |task: &QueuedTask, step| {
        let mut moved = task.clone();
        moved.step = step;
        BusEvent::QueueTask(Arc::new(moved))
    };
    for step in QueueStep::ALL {
        let mut known = Known::default();
        known.learns(&BusEvent::QueueTask(Arc::new(task_in(step, None))));
        let at_work = matches!(
            step,
            QueueStep::Preparing | QueueStep::Starting | QueueStep::Working | QueueStep::Checking
        );
        assert_eq!(told(&known).works, usize::from(at_work), "{step:?}");
    }
    let mut known = Known::default();
    let totals = session("Totals", AgentStatus::Idle);
    let task = task_in(QueueStep::Preparing, Some(&totals));
    known.learns(&BusEvent::Session(Arc::clone(&totals)));
    known.learns(&BusEvent::QueueTask(Arc::new(task.clone())));
    assert_eq!(told(&known).works, 1, "its agent has not begun yet");
    known.learns(&now_as(&totals, AgentStatus::Working));
    known.learns(&now_in(&task, QueueStep::Working));
    assert_eq!(told(&known).works, 1, "the task and its session are one");
    known.learns(&now_as(&totals, AgentStatus::NeedsYou));
    known.learns(&now_in(&task, QueueStep::Asked));
    let roll = told(&known);
    assert_eq!((roll.works, names(&roll)), (0, vec!["Totals"]));
    known.learns(&now_as(&totals, AgentStatus::Idle));
    known.learns(&now_in(&task, QueueStep::Checking));
    assert_eq!(told(&known).works, 1, "its check runs");
    known.learns(&now_in(&task, QueueStep::Done));
    assert!(!told(&known).says_something());
    known.learns(&now_in(&task, QueueStep::Starting));
    known.learns(&BusEvent::QueueTaskRemoved(task.id));
    assert!(known.has_nobody());
}

#[test]
fn only_sessions_cards_and_tasks_of_the_queue_are_heard() {
    let totals = session("Totals", AgentStatus::Working);
    assert!(Known::is_about(&BusEvent::Session(Arc::clone(&totals))));
    assert!(Known::is_about(&BusEvent::SessionDeleted(totals.id)));
    let card = request(&totals, "r1", "make", 0);
    assert!(Known::is_about(&BusEvent::Trace(Arc::new(card))));
    let said = TraceEvent::new(totals.id, Stage::Direct, "claude", TraceKind::Message, "hi");
    assert!(!Known::is_about(&BusEvent::Trace(Arc::new(said))));
    let task = task_in(QueueStep::Working, None);
    assert!(Known::is_about(&BusEvent::QueueTaskRemoved(task.id)));
    assert!(Known::is_about(&BusEvent::QueueTask(Arc::new(task))));
}
