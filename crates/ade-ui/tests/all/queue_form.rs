use std::sync::Arc;

use ade_core::{
    AfterRule, BusEvent, LidGuard, LidHold, Project, QueueDo, QueueDraft, QueueRules, QueuedTask,
    Store, TaskAfter, TaskCheck,
};
use ade_ui::cockpit::CenterView;
use ade_ui::{ids, new_task, prefs, toasts};
use chrono::Local;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::keys::{bind, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::stored::{Stand, stand_at_a_host};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{frame, project, wait_until};

const MANY: usize = 9;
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
    press(cx, "cmd-shift-n");
    assert!(bounds(cx, ids::NEW_TASK_FORM).is_some(), "the form is open");
    cx.simulate_input(text);
    press(cx, "enter");
    wait_for_so_many(stand, many, cx);
    is_over(cx);
}

fn is_over(cx: &mut VisualTestContext) {
    wait_until(cx, "the form to close", |cx| {
        !cx.update(|window, cx| window.has_active_dialog(cx))
    });
    pass(UNTIL_IT_STANDS, cx);
}

fn starts_at_a_time(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.click(ids::NEW_TASK_START, cx));
    frame(cx);
    for key in ["up", "up", "enter"] {
        press(cx, key);
    }
}

fn told(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let told = window.try_find(ids::NEW_TASK_NEEDS);
        let told = told.and_then(|told| told.label().map(str::to_owned));
        told.unwrap_or_default()
    })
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
    for text in TEXTS {
        writes_and_adds(&stand, text, cx);
    }
    let all = tasks(&stand, cx);
    let texts: Vec<&str> = all.iter().map(|task| task.text.as_str()).collect();
    assert_eq!(texts, TEXTS, "in the order they were written");
    let of = |task: &QueuedTask| (task.place, task.check.clone(), task.after, task.model);
    assert!(all.iter().all(|task| of(task) == of(&all[0])));
    for task in &all {
        assert!(bounds(cx, ids::queue_task(task.id)).is_some(), "on Home");
    }
}

#[gpui_kit::test]
fn a_task_of_the_queue_is_changed_in_the_same_form(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    writes_and_adds(&stand, TEXTS[0], cx);
    writes_and_adds(&stand, TEXTS[1], cx);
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
fn an_added_task_stands_in_a_long_queue_too(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let project = stand
        .cockpit
        .read_with(cx, |it, _| it.state().projects()[0].id);
    for at in 0..MANY {
        let draft = QueueDraft::new(project, format!("Task {at}"));
        stand
            .cockpit
            .update(cx, |it, cx| it.tells_the_queue(QueueDo::Add(draft), cx));
        wait_for_so_many(&stand, at + 1, cx);
    }
    let shown = |stand: &Stand, cx: &mut VisualTestContext| {
        let last = tasks(stand, cx).last().unwrap().id;
        bounds(cx, ids::queue_task(last)).is_some()
    };
    assert!(!shown(&stand, cx), "the end of a long queue is folded");
    writes_and_adds(&stand, TEXTS[0], cx);
    assert!(shown(&stand, cx), "what was added is seen");
}

#[gpui_kit::test]
fn away_from_home_a_toast_says_where_the_task_went(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    stand.cockpit.update(cx, |it, cx| it.show_settings(cx));
    frame(cx);
    writes_and_adds(&stand, TEXTS[0], cx);
    let toast = cx.update(|_, cx| toasts::shown(cx)).remove(0);
    assert_eq!(toast.message().as_ref(), TEXTS[0]);
    assert_eq!(toast.heading().unwrap().as_ref(), "In the queue now");
}

#[gpui_kit::test]
fn the_hour_of_a_task_is_a_value_and_not_a_hint(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input(TEXTS[0]);
    assert!(bounds(cx, ids::NEW_TASK_NEEDS).is_none());
    starts_at_a_time(cx);
    let needs = bounds(cx, ids::NEW_TASK_NEEDS).expect("what the night needs");
    let clock = bounds(cx, ids::NEW_TASK_CLOCK).expect("the hour");
    assert!(needs.top() >= clock.bottom());
    cx.update(|window, cx| window.click(ids::NEW_TASK_ADD, cx));
    wait_for_so_many(&stand, 1, cx);
    let TaskAfter::Time(at) = tasks(&stand, cx)[0].after else {
        panic!("it waits for an hour");
    };
    let at = at.with_timezone(&Local).format("%H:%M").to_string();
    assert_eq!(at, "02:00");
}

#[gpui_kit::test]
fn a_wrong_hour_is_told_at_once_and_nothing_can_be_added(cx: &mut TestAppContext) {
    const WRONG: &str = "Write the time like 02:00.";
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input(TEXTS[0]);
    starts_at_a_time(cx);
    let clock = bounds(cx, ids::NEW_TASK_CLOCK).unwrap();
    click_on(cx, clock.center());
    press(cx, "end");
    cx.simulate_input("99");
    frame(cx);
    assert_ne!(told(cx), WRONG, "a clock takes no sixth sign");
    press(cx, "cmd-a");
    cx.simulate_input("25:00");
    frame(cx);
    assert_eq!(told(cx), WRONG);
    cx.update(|window, cx| window.click(ids::NEW_TASK_ADD, cx));
    press(cx, "enter");
    frame(cx);
    assert!(bounds(cx, ids::NEW_TASK_FORM).is_some(), "the form stays");
    assert!(tasks(&stand, cx).is_empty());
    press(cx, "cmd-a");
    cx.simulate_input("2:30");
    frame(cx);
    assert_ne!(told(cx), WRONG);
    cx.update(|window, cx| window.click(ids::NEW_TASK_ADD, cx));
    wait_for_so_many(&stand, 1, cx);
}

#[gpui_kit::test]
fn the_field_of_a_task_is_as_tall_as_its_words(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    let tall = |cx: &mut VisualTestContext| {
        frame(cx);
        bounds(cx, ids::NEW_TASK_TEXT).unwrap().size.height
    };
    cx.simulate_input("Receipts");
    let one = tall(cx);
    press(cx, "shift-enter");
    cx.simulate_input("for expenses");
    let two = tall(cx);
    assert!(two > one, "{one:?} {two:?}");
    for _ in 0..12 {
        press(cx, "shift-enter");
    }
    let most = tall(cx);
    assert!(most < one * 7., "{one:?} {most:?}");
}

#[gpui_kit::test]
fn a_project_without_checks_is_told_at_the_choice_and_leads_to_them(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let project = stand
        .cockpit
        .read_with(cx, |it, _| it.state().projects()[0].id);
    let mut draft = QueueDraft::new(project, "Receipts for expenses");
    draft.check = TaskCheck::Project;
    stand
        .cockpit
        .update(cx, |it, cx| it.tells_the_queue(QueueDo::Add(draft), cx));
    wait_for_so_many(&stand, 1, cx);
    let id = tasks(&stand, cx)[0].id;
    cx.update(|window, cx| new_task::edit(&stand.cockpit, id, window, cx));
    frame(cx);
    let label = cx.update(|window, _| {
        let told = window.try_find(ids::NEW_TASK_WITHOUT_CHECKS);
        told.and_then(|told| told.label().map(str::to_owned))
    });
    assert_eq!(
        label.as_deref(),
        Some("This project has no checks, so nobody checks the result.")
    );
    cx.update(|window, cx| window.click(ids::NEW_TASK_ADDS_CHECKS, cx));
    is_over(cx);
    let view = stand.cockpit.read_with(cx, |it, _| it.view());
    assert_eq!(view, CenterView::Project(project));
}

fn told_to_the_host(folder: &std::path::Path) -> Option<String> {
    for entry in std::fs::read_dir(folder).ok()?.flatten() {
        let path = entry.path();
        let found = match path.is_dir() {
            true => told_to_the_host(&path),
            false if path.ends_with("queue.json") => std::fs::read_to_string(&path).ok(),
            false => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

#[gpui_kit::test]
fn the_switch_reaches_the_host_and_the_task_form_asks_only_for_power(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input(TEXTS[0]);
    starts_at_a_time(cx);
    assert_eq!(told(cx), "Leave the Mac plugged in, with its lid open");
    let host_knows = |is_on: bool| {
        let wanted = format!("\"lid_closed\":{is_on}");
        let told = told_to_the_host(stand.folder.path());
        told.is_some_and(|told| told.contains(&wanted))
    };
    let copies = stand.folder.path().join("worktrees");
    stand
        .cockpit
        .update(cx, |it, _| it.use_worktrees(Some(copies)));

    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.lid_closed = true));
    frame(cx);
    assert_eq!(told(cx), "Leave the Mac plugged in; its lid may be closed");
    wait_until(cx, "the host to know the switch is on", |_| {
        host_knows(true)
    });

    let the_host_says = |lid: LidHold, cx: &mut VisualTestContext| {
        let rules = QueueRules {
            lid,
            ..QueueRules::default()
        };
        let state = BusEvent::QueueState(Arc::new(rules));
        crate::support::feed(&stand.shell, cx, vec![state]);
        frame(cx);
        told(cx)
    };
    for lid in [
        LidHold::Refused,
        LidHold::NotGivenBack,
        LidHold::Unread(LidGuard::Power),
        LidHold::HeldBack(LidGuard::Heat),
    ] {
        let asks = the_host_says(lid, cx);
        assert_eq!(
            asks, "Leave the Mac plugged in, with its lid open",
            "{lid:?}"
        );
    }
    let asks = the_host_says(LidHold::Holds, cx);
    assert_eq!(asks, "Leave the Mac plugged in; its lid may be closed");

    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.lid_closed = false));
    wait_until(cx, "the host to know the switch is off", |_| {
        host_knows(false)
    });
}
