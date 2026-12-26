use std::sync::Arc;

use ade_core::{AfterRule, Project, QueueDo, QueuedTask, Store, TaskAfter};
use ade_ui::{ids, new_task};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::stored::{Stand, stand_at_a_host};
use crate::support::{frame, project, wait_until};

const TEXTS: [&str; 5] = [
    "Receipts for expenses",
    "Cover the exporter",
    "Move the invoice table",
    "Idempotency keys",
    "Shell completions",
];

pub fn paused_queue(cx: &mut TestAppContext) -> (Stand, &mut VisualTestContext) {
    paused_queue_of(|_| project("shop"), cx)
}

pub fn paused_queue_of(
    project: impl FnOnce(&Stand) -> Project,
    cx: &mut TestAppContext,
) -> (Stand, &mut VisualTestContext) {
    let (stand, cx) = stand_at_a_host(cx);
    Store::open(&stand.file())
        .unwrap()
        .upsert_project(&project(&stand))
        .unwrap();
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
    wait_until(cx, "the queue to pause", |cx| {
        cockpit.read_with(cx, |it, _| it.state().queue().rules().paused)
    });
    frame(cx);
    (stand, cx)
}

pub fn opens_the_form(stand: &Stand, cx: &mut VisualTestContext) {
    cx.update(|window, cx| new_task::open(&stand.cockpit, window, cx));
    frame(cx);
}

pub fn tasks(stand: &Stand, cx: &mut VisualTestContext) -> Vec<QueuedTask> {
    stand.cockpit.read_with(cx, |it, _| {
        let tasks = it.state().queue().tasks().iter();
        tasks.map(|task| QueuedTask::clone(task)).collect()
    })
}

fn wait_for_so_many(stand: &Stand, many: usize, cx: &mut VisualTestContext) {
    wait_until(cx, "the queue to have the tasks", |cx| {
        tasks(stand, cx).len() == many
    });
    frame(cx);
}

fn writes_and_adds(stand: &Stand, text: &str, cx: &mut VisualTestContext) {
    let many = tasks(stand, cx).len() + 1;
    cx.simulate_input(text);
    press(cx, "enter");
    wait_for_so_many(stand, many, cx);
}

#[gpui_kit::test]
fn the_choices_of_the_agent_stand_in_one_line_as_in_a_new_session(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    assert!(bounds(cx, ids::NEW_TASK_MODEL).is_none());
    cx.update(|window, cx| window.click(ids::NEW_TASK_CHOICES, cx));
    frame(cx);
    for id in [
        ids::NEW_TASK_MODEL,
        ids::NEW_TASK_EFFORT,
        ids::NEW_TASK_MODE,
    ] {
        assert!(bounds(cx, id).is_some(), "{id}");
    }
}

#[gpui_kit::test]
fn five_tasks_go_into_the_queue_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    assert!(bounds(cx, ids::NEW_TASK_FORM).is_some(), "the form is open");
    for text in TEXTS {
        writes_and_adds(&stand, text, cx);
    }
    press(cx, "enter");
    frame(cx);
    let all = tasks(&stand, cx);
    let texts: Vec<&str> = all.iter().map(|task| task.text.as_str()).collect();
    assert_eq!(texts, TEXTS, "in the order they were written");
    let of = |task: &QueuedTask| (task.place, task.check.clone(), task.after, task.model);
    assert!(all.iter().all(|task| of(task) == of(&all[0])));
    press(cx, "escape");
    frame(cx);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_task_of_the_queue_is_changed_in_the_same_form(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    writes_and_adds(&stand, TEXTS[0], cx);
    writes_and_adds(&stand, TEXTS[1], cx);
    press(cx, "escape");
    frame(cx);
    let [first, second] = &tasks(&stand, cx)[..] else {
        panic!("two tasks");
    };
    let mut draft = second.draft();
    draft.after = TaskAfter::Task(first.id, AfterRule::Good);
    let id = second.id;
    stand.cockpit.update(cx, |it, cx| {
        it.tells_the_queue(QueueDo::Edit(id, draft.clone()), cx);
    });
    let known = |cx: &mut VisualTestContext| {
        let task = stand
            .cockpit
            .read_with(cx, |it, _| it.state().queue().task(id).cloned());
        QueuedTask::clone(&task.unwrap())
    };
    wait_until(cx, "the second to wait for the first", |cx| {
        known(cx).after == draft.after
    });
    cx.update(|window, cx| new_task::edit(&stand.cockpit, id, window, cx));
    frame(cx);
    press(cx, "end");
    cx.simulate_input(" with tests");
    press(cx, "enter");
    wait_until(cx, "the text to change", |cx| {
        known(cx).text.ends_with("with tests")
    });
    let changed = known(cx);
    assert_eq!(changed.after, draft.after, "the other choices stay");
    assert_eq!(changed.id, id);
}

#[gpui_kit::test]
fn the_last_one_is_taken_back(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    writes_and_adds(&stand, TEXTS[0], cx);
    writes_and_adds(&stand, TEXTS[1], cx);
    let undo = bounds(cx, ids::NEW_TASK_UNDO).expect("the undo of the last");
    crate::support::pointer::click_on(cx, undo.center());
    wait_for_so_many(&stand, 1, cx);
    assert_eq!(tasks(&stand, cx)[0].text, TEXTS[0]);
}
