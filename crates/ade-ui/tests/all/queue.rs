use std::sync::Arc;

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::{cockpit, feed, frame, open, project, session};
use ade_core::{
    AgentStatus, BusEvent, Project, QueueDraft, QueueReason, QueueStep, QueuedTask, SessionId, time,
};
use ade_ui::{Shell, ids};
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
        assert!(rows.windows(2).all(|two| two[0].bottom() <= two[1].top()));
        assert!(rows.iter().all(|row| row.right() <= px(width)), "{width}");
    }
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
    frame(cx);
    let shown =
        |cx: &mut VisualTestContext, id: SessionId| bounds(cx, ids::home_card(id)).is_some();
    assert!(!shown(cx, first.id) && shown(cx, second.id));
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
