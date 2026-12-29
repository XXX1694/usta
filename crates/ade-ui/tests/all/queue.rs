use std::sync::Arc;

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{cockpit, feed, frame, open, project, session, wait_until};
use ade_core::{
    AgentStatus, BusEvent, Cost, Morning, Notice, Outcome, Project, QueueDraft, QueueReason,
    QueueRules, QueueStep, QueuedTask, SessionId, time,
};
use ade_ui::{Shell, ids, new_task};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

const WIDTHS: [f32; 3] = [1440., 1000., 880.];

fn task(project: &Project, text: &str, position: u32) -> QueuedTask {
    QueuedTask::new(QueueDraft::new(project.id, text), position, time::now())
}

fn told(task: &QueuedTask) -> BusEvent {
    BusEvent::QueueTask(Arc::new(task.clone()))
}

fn home<'a>(
    cx: &'a mut TestAppContext,
    project: &Project,
    tasks: &[QueuedTask],
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let mut events = vec![BusEvent::Project(Arc::new(project.clone()))];
    events.extend(tasks.iter().map(told));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(WIDTHS[0]), px(900.)));
    frame(cx);
    (shell, cx)
}

#[gpui_kit::test]
fn the_tasks_of_the_queue_stand_on_home_in_their_order(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let texts = ["Receipts", "Exporter tests", "Invoice table", "Refund keys"];
    let tasks: Vec<QueuedTask> = (0..)
        .zip(texts)
        .map(|(at, it)| task(&harbor, it, at))
        .collect();
    let (_shell, cx) = home(cx, &harbor, &tasks);
    assert!(bounds(cx, ids::QUEUE_IN_THE_SIDEBAR).is_some());
    for width in WIDTHS {
        cx.simulate_resize(size(px(width), px(800.)));
        frame(cx);
        let head = bounds(cx, ids::QUEUE_STANDS).unwrap();
        let rows: Vec<_> = tasks
            .iter()
            .map(|task| bounds(cx, ids::queue_task(task.id)).unwrap())
            .collect();
        assert!(head.bottom() <= rows[0].top(), "{width}");
        assert!(head.right() <= px(width) && head.size.height >= px(38.));
        assert!(rows.windows(2).all(|two| two[0].bottom() <= two[1].top()));
        assert!(rows.iter().all(|row| row.right() <= px(width)), "{width}");
    }
}

#[gpui_kit::test]
fn a_narrow_window_gives_the_head_of_the_queue_lines_of_its_own(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let tasks = [task(&harbor, "Receipts", 0)];
    let (shell, cx) = home(cx, &harbor, &tasks);
    let rules = QueueRules {
        paused: true,
        ..QueueRules::default()
    };
    feed(&shell, cx, vec![BusEvent::QueueState(Arc::new(rules))]);
    for (width, is_tall) in [(1440., true), (1000., true), (880., true)] {
        cx.simulate_resize(size(px(width), px(800.)));
        frame(cx);
        let head = bounds(cx, ids::QUEUE_STANDS).unwrap();
        let act = bounds(cx, ids::QUEUE_ACT).unwrap();
        let row = bounds(cx, ids::queue_task(tasks[0].id)).unwrap();
        assert_eq!(head.size.height > px(48.), is_tall, "{width} {head:?}");
        assert!(act.right() <= head.right() + px(1.), "{width} {act:?}");
        assert!(head.bottom() <= row.top(), "{width} {head:?} {row:?}");
    }
}

#[gpui_kit::test]
fn the_queue_names_the_project_that_would_stop_it(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (shell, cx) = home(cx, &harbor, &[]);
    let folder = tempfile::tempdir().unwrap();
    let config = folder.path().join("claude.json");
    let trusts = |projects: serde_json::Value| {
        let known = serde_json::json!({ "hasCompletedOnboarding": true, "projects": projects });
        std::fs::write(&config, known.to_string()).unwrap();
    };
    trusts(serde_json::json!({}));
    let known = cockpit(&shell, cx);
    known.update(cx, |it, _| it.read_greetings_from(Some(config.clone())));
    feed(&shell, cx, vec![told(&task(&harbor, "Receipts", 0))]);
    let is_named = |cx: &mut VisualTestContext| bounds(cx, ids::QUEUE_OPENS_CLAUDE).is_some();
    wait_until(cx, "the queue to name it", |cx| is_named(cx));
    cx.simulate_resize(size(px(880.), px(640.)));
    frame(cx);
    let words = bounds(cx, ids::QUEUE_STANDS).unwrap();
    let opens = bounds(cx, ids::QUEUE_OPENS_CLAUDE).unwrap();
    let away = (opens.left() - words.left()).abs();
    assert!(away <= px(1.), "{opens:?} begins where {words:?} begin");
    assert!(opens.top() > words.center().y, "{opens:?} {words:?}");

    let root = harbor.root.to_string_lossy().into_owned();
    trusts(serde_json::json!({ root: { "hasTrustDialogAccepted": true } }));
    known.update(cx, |it, cx| it.comes_back(cx));
    wait_until(cx, "the queue to go on as usual", |cx| !is_named(cx));
}

#[gpui_kit::test]
fn a_task_that_waits_for_its_limit_is_told_only_in_the_queue(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let mut limited = task(&harbor, "Uneven splits", 0);
    let mut works = task(&harbor, "Trip export", 1);
    let (first, second) = (
        session(&harbor, "Uneven splits", AgentStatus::Idle),
        session(&harbor, "Trip export", AgentStatus::Working),
    );
    (limited.step, limited.session_id) = (QueueStep::Limited, Some(first.id));
    limited.reason = Some(QueueReason::FiveHour);
    (works.step, works.session_id) = (QueueStep::Working, Some(second.id));
    let (shell, cx) = home(cx, &harbor, &[limited.clone(), works.clone()]);
    let sessions = [&first, &second].map(|one| BusEvent::Session(Arc::new(one.clone())));
    feed(&shell, cx, sessions.to_vec());
    pass(UNTIL_IT_STANDS, cx);
    let shown =
        |cx: &mut VisualTestContext, id: SessionId| bounds(cx, ids::home_card(id)).is_some();
    assert!(!shown(cx, first.id), "it waits, the queue tells of it");
    assert!(shown(cx, second.id), "it works, it is a session");
    let row = |id| ids::queue_task(id);
    assert!(bounds(cx, row(limited.id)).is_some());
    assert!(bounds(cx, row(works.id)).is_none());
}

#[gpui_kit::test]
fn a_task_taken_out_by_mistake_comes_back(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let tasks = [
        task(&harbor, "Receipts", 0),
        task(&harbor, "Refund keys", 1),
    ];
    let (shell, cx) = home(cx, &harbor, &tasks);
    let row = ids::queue_task(tasks[0].id);
    for _ in 0..20 {
        if has_focus(cx, row.clone()) {
            break;
        }
        press(cx, "tab");
    }
    assert!(has_focus(cx, row), "Tab never reached the queue");
    let leaves = |cx: &mut VisualTestContext| {
        cockpit(&shell, cx).read_with(cx, |it, _| it.is_leaving_the_queue(tasks[0].id))
    };
    press(cx, "backspace");
    assert!(leaves(cx));
    press(cx, "enter");
    assert!(!leaves(cx));
}

fn over(task: &mut QueuedTask, step: QueueStep, outcome: Outcome) -> BusEvent {
    task.step = step;
    task.ended_at = Some(time::now());
    BusEvent::QueueMorning(Arc::new(Morning {
        task: task.id,
        outcome,
        reason: task.reason.clone(),
        proof: None,
        notices: vec![Notice::PrivateFiles(vec![".env".to_owned()])],
        cost: Cost {
            seconds: 54 * 60,
            dollars: Some(2.8),
            ..Cost::default()
        },
        stretches: Vec::new(),
        made_at: time::now(),
    }))
}

fn never_begun(task: &mut QueuedTask) -> BusEvent {
    let BusEvent::QueueMorning(told) = over(task, QueueStep::Skipped, Outcome::Skipped) else {
        unreachable!()
    };
    BusEvent::QueueMorning(Arc::new(Morning {
        cost: Cost::default(),
        notices: Vec::new(),
        ..Morning::clone(&told)
    }))
}

#[gpui_kit::test]
fn the_morning_tells_what_failed_first_and_forgets_what_was_seen(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let texts = ["Receipts", "Exporter tests", "Invoice table", "Refund keys"];
    let mut tasks: Vec<QueuedTask> = (0..)
        .zip(texts)
        .map(|(at, it)| task(&harbor, it, at))
        .collect();
    let session = session(&harbor, "Receipts", AgentStatus::Done);
    tasks[0].session_id = Some(session.id);
    for at in [1, 2] {
        tasks[at].session_id = Some(SessionId::new());
    }
    tasks[2].reason = Some(QueueReason::Silent);
    tasks[3].reason = Some(QueueReason::BeforeNotGood);
    let mornings = [
        over(&mut tasks[0], QueueStep::Done, Outcome::Proven),
        over(&mut tasks[1], QueueStep::Failed, Outcome::Failed),
        over(&mut tasks[2], QueueStep::Stopped, Outcome::Stopped),
        never_begun(&mut tasks[3]),
    ];
    let (shell, cx) = home(cx, &harbor, &tasks);
    let mut events = vec![BusEvent::Session(Arc::new(session.clone()))];
    events.extend(mornings);
    feed(&shell, cx, events);
    for width in WIDTHS {
        cx.simulate_resize(size(px(width), px(800.)));
        frame(cx);
        let top = |cx: &mut VisualTestContext, at: usize| {
            let row = bounds(cx, ids::queue_over(tasks[at].id));
            row.unwrap().top()
        };
        let tops = [1, 0, 2, 3].map(|at| top(cx, at));
        assert!(tops.is_sorted(), "{width} {tops:?}");
        let spent = |cx: &mut VisualTestContext, at: usize| {
            let own = bounds(cx, ids::queue_over_spent(tasks[at].id));
            own.map(|own| own.right())
        };
        let edges = [0, 1, 2].map(|at| spent(cx, at));
        let is_one = edges.iter().all(|edge| *edge == edges[0]);
        assert!(is_one, "one column: {width} {edges:?}");
        assert_eq!(
            edges[0], None,
            "a lane has no column of its own for what a task took"
        );
        assert_eq!(spent(cx, 3), None, "a skipped task did not work");
    }
    assert!(
        bounds(cx, ids::home_card(session.id)).is_none(),
        "it is told once"
    );
    let mut seen = tasks[1].clone();
    seen.seen_at = Some(time::now());
    feed(&shell, cx, vec![told(&seen)]);
    frame(cx);
    crate::support::wakeups::pass(60, cx);
    assert!(bounds(cx, ids::queue_over(seen.id)).is_none());
}

#[gpui_kit::test]
fn a_window_without_a_queue_says_so(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let harbor = project("harbor_app");
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(harbor))]);
    cx.simulate_resize(size(px(WIDTHS[0]), px(900.)));
    frame(cx);
    let form = cockpit(&shell, cx);
    cx.update(|window, cx| new_task::open(&form, window, cx));
    pass(UNTIL_IT_STANDS, cx);
    assert!(
        bounds(cx, ids::toast(1)).is_some(),
        "nothing happens in silence"
    );
}
