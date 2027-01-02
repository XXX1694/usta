use std::sync::Arc;

use ade_core::forecast::{Forecast, Ground, PlanStep};
use ade_core::{
    ModelChoice, PlanSeen, PlanWindow, Project, QueueDo, QueueDraft, QueueRun, QueueStep,
    QueuedTask, RunWhy, SessionId, Store, time,
};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use uuid::Uuid;

use crate::queue_form::tasks;
use crate::support::keys::bind;
use crate::support::pointer::bounds;
use crate::support::stored::{Stand, stand_at_a_host_with};
use crate::support::{frame, project, wait_until};

const COST: f64 = 1.;
const RESERVE: u8 = 20;

fn a_history_of(finished: usize, used: u8, stand: &Stand, harbor: &Project) {
    let store = Store::open(&stand.file()).unwrap();
    store.upsert_project(harbor).unwrap();
    let now = time::now();
    for at in 0..finished {
        let mut draft = QueueDraft::new(harbor.id, format!("Done {at}"));
        draft.model = ModelChoice::Opus;
        let place = store.next_in_the_queue().unwrap();
        let mut task = QueuedTask::new(draft, place, now);
        (task.step, task.ended_at, task.seen_at) = (QueueStep::Done, Some(now), Some(now));
        store.put_in_the_queue(&task, Uuid::now_v7()).unwrap();
        let mut run = QueueRun::begins(task.id, 1, SessionId::new(), RunWhy::First, now);
        run.dollars = Some(COST);
        store.keep_run(&run).unwrap();
    }
    for at in 1..=5 {
        let step = PlanStep {
            window: PlanWindow::FiveHour,
            resets_at: None,
            from_at: now - TimeDelta::hours(at + 1),
            to_at: now - TimeDelta::hours(at),
            rise: 5,
            dollars: COST,
        };
        store.keep_plan_step(&step).unwrap();
    }
    let seen = PlanSeen {
        window: PlanWindow::FiveHour,
        used,
        resets_at: Some(now + TimeDelta::hours(3)),
        seen_at: now,
    };
    store.keep_plan_seen(&seen).unwrap();
}

fn a_queue_after(
    finished: usize,
    used: u8,
    cx: &mut TestAppContext,
) -> (Stand, Project, &mut VisualTestContext) {
    let harbor = project("harbor");
    let known = harbor.clone();
    let (stand, cx) = stand_at_a_host_with(cx, move |stand| {
        a_history_of(finished, used, stand, &known);
    });
    bind(&stand.shell, cx);
    stand.opens(cx);
    let host = Arc::clone(stand.host.as_ref().unwrap());
    let cockpit = stand.cockpit.clone();
    wait_until(cx, "the project to be shown", |cx| {
        cockpit.read_with(cx, |it, _| it.state().projects().len() == 1)
    });
    cockpit.update(cx, |it, cx| {
        it.queue_lives_at(host, cx);
        it.tells_the_queue(QueueDo::Pause, cx);
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    (stand, harbor, cx)
}

fn adds(stand: &Stand, harbor: &Project, names: &[&str], cx: &mut VisualTestContext) {
    let drafts = names.iter().map(|name| {
        let mut draft = QueueDraft::new(harbor.id, *name);
        draft.model = ModelChoice::Opus;
        draft
    });
    let drafts: Vec<QueueDraft> = drafts.collect();
    let many = tasks(stand, cx).len() + drafts.len();
    stand.cockpit.update(cx, |it, cx| {
        it.tells_the_queue(QueueDo::Several(drafts), cx);
    });
    wait_until(cx, "the tasks to be in the queue", |cx| {
        tasks(stand, cx).len() >= many
    });
}

fn foretold(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let told = window.try_find(ids::QUEUE_FORECAST)?;
        told.label().map(str::to_owned)
    })
}

fn waits_for_a_word(cx: &mut VisualTestContext) -> String {
    wait_until(cx, "the forecast", |cx| foretold(cx).is_some());
    foretold(cx).unwrap()
}

#[gpui_kit::test]
fn the_head_of_the_queue_tells_the_forecast_of_the_history(cx: &mut TestAppContext) {
    let (stand, harbor, cx) = a_queue_after(5, 70, cx);
    adds(&stand, &harbor, &["Receipts", "Exporter", "Invoices"], cx);
    let told = waits_for_a_word(cx);
    assert_eq!(
        told,
        "The queue takes about 15% of the 5-hour limit. \
         May not run before your 20% is reached: “Invoices”."
    );
    let store = Store::open(&stand.file()).unwrap();
    let now = time::now();
    let ground = Ground {
        prices: &store.prices(harbor.id, now).unwrap(),
        steps: &store.plan_steps().unwrap(),
        seen: &store.plan_seen().unwrap(),
        pays_by_key: false,
        reserve: RESERVE,
        now,
    };
    let alone = Forecast::of(&[ModelChoice::Opus; 3], &ground);
    let shown = stand.cockpit.read_with(cx, |it, _| {
        it.forecast_of_the_queue().map(|it| it.whole.clone())
    });
    assert_eq!(shown, Some(alone), "the same forecast as anywhere");

    let first = tasks(&stand, cx).into_iter().find(|it| !it.step.is_over());
    for width in [1440., 1000., 880.] {
        cx.simulate_resize(size(px(width), px(800.)));
        frame(cx);
        let words = bounds(cx, ids::QUEUE_FORECAST).unwrap();
        let above = bounds(cx, ids::QUEUE_STANDS).unwrap();
        let row = bounds(cx, ids::queue_task(first.as_ref().unwrap().id)).unwrap();
        assert!(above.bottom() <= words.top() + px(1.), "{width}");
        assert!(words.bottom() <= row.top(), "{width} {words:?} {row:?}");
        assert!(words.right() <= px(width), "{width}");
    }
}

#[gpui_kit::test]
fn after_a_few_tasks_the_queue_keeps_its_forecast_to_itself(cx: &mut TestAppContext) {
    let (stand, harbor, cx) = a_queue_after(2, 70, cx);
    adds(&stand, &harbor, &["Receipts"], cx);
    wait_until(cx, "the queue to count", |cx| {
        let cockpit = &stand.cockpit;
        cockpit.read_with(cx, |it, _| it.forecast_of_the_queue().is_some())
    });
    assert_eq!(foretold(cx), None);
}
