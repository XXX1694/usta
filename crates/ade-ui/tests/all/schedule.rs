use std::sync::Arc;

use ade_core::{
    BusEvent, Cost, Morning, Notice, Outcome, QueueDo, QueueDraft, QueueReason, QueueStep, Routine,
    RoutineDays, RoutineDo, RoutineDraft, RoutineId, SessionId, time,
};
use ade_ui::closed::as_in_a_release;
use ade_ui::{ids, new_task};
use chrono::{NaiveTime, Weekday};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use crate::queue_form::{opens_the_form, paused_queue};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::stored::Stand;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{cockpit, feed, frame, open, project, wait_until};

const TEXT: &str = "Check the dependencies";
const WIDTHS: [f32; 3] = [1440., 1000., 880.];

fn nine(text: &str, project: ade_core::ProjectId) -> RoutineDraft {
    RoutineDraft {
        task: QueueDraft::new(project, text),
        days: RoutineDays::Weekdays,
        clock: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
    }
}

fn routines(stand: &Stand, cx: &mut VisualTestContext) -> Vec<Routine> {
    stand.cockpit.read_with(cx, |it, _| {
        let all = it.state().queue().routines().iter();
        all.map(|routine| Routine::clone(routine)).collect()
    })
}

fn the_only_one(stand: &Stand, cx: &mut VisualTestContext) -> Routine {
    wait_until(cx, "the schedule to be known", |cx| {
        routines(stand, cx).len() == 1
    });
    frame(cx);
    routines(stand, cx).remove(0)
}

fn puts_one(stand: &Stand, cx: &mut VisualTestContext) -> Routine {
    stand.cockpit.update(cx, |it, cx| {
        let project = it.state().projects()[0].id;
        let wants = RoutineDo::Add(nine(TEXT, project));
        it.tells_the_queue(QueueDo::Routine(wants), cx);
    });
    let routine = the_only_one(stand, cx);
    pass(UNTIL_IT_STANDS, cx);
    routine
}

fn told_in_the_form(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, _| {
        let told = window.try_find(ids::NEW_TASK_TOLD)?;
        told.label().map(ToString::to_string)
    })
}

#[gpui_kit::test]
fn a_task_is_put_on_a_schedule_in_the_form_of_a_task(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input(TEXT);
    assert!(bounds(cx, ids::NEW_TASK_PLACE).is_some());
    let start = bounds(cx, ids::NEW_TASK_START).unwrap();
    click_on(cx, start.center());
    press(cx, "up");
    press(cx, "enter");
    frame(cx);
    assert!(
        bounds(cx, ids::NEW_TASK_DAYS).is_some(),
        "the days are asked"
    );
    assert!(
        bounds(cx, ids::NEW_TASK_PLACE).is_none(),
        "every run has a worktree of its own"
    );
    let told = told_in_the_form(cx).unwrap();
    assert!(told.starts_with("First run: "), "{told}");
    assert!(told.contains("Nobody checks the result"), "{told}");
    let add = bounds(cx, ids::NEW_TASK_ADD).unwrap();
    click_on(cx, add.center());
    let routine = the_only_one(&stand, cx);
    assert_eq!(routine.draft.task.text, TEXT);
    assert_eq!(routine.draft.days, RoutineDays::Weekdays);
    assert_eq!(routine.draft.clock.to_string(), "09:00:00");
    pass(UNTIL_IT_STANDS, cx);
    assert!(bounds(cx, ids::NEW_TASK_FORM).is_none(), "the form is over");
    assert!(
        bounds(cx, ids::routine(routine.id)).is_some(),
        "Home shows it"
    );
}

#[gpui_kit::test]
fn a_schedule_waits_until_its_hour_is_one(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    opens_the_form(&stand, cx);
    cx.simulate_input(TEXT);
    let start = bounds(cx, ids::NEW_TASK_START).unwrap();
    click_on(cx, start.center());
    press(cx, "up");
    press(cx, "enter");
    frame(cx);
    let hour = bounds(cx, ids::NEW_TASK_HOUR).unwrap();
    click_on(cx, hour.center());
    press(cx, "cmd-a");
    cx.simulate_input("9:75");
    frame(cx);
    let add = bounds(cx, ids::NEW_TASK_ADD).unwrap();
    click_on(cx, add.center());
    frame(cx);
    assert!(bounds(cx, ids::NEW_TASK_FORM).is_some(), "the form stays");
    assert!(routines(&stand, cx).is_empty());
    press(cx, "backspace");
    let add = bounds(cx, ids::NEW_TASK_ADD).unwrap();
    click_on(cx, add.center());
    let routine = the_only_one(&stand, cx);
    assert_eq!(routine.draft.clock.to_string(), "09:07:00");
}

#[gpui_kit::test]
fn a_schedule_is_turned_off_with_one_click_and_changed_with_enter(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let routine = puts_one(&stand, cx);
    let switch = bounds(cx, ids::routine_switch(routine.id)).unwrap();
    click_on(cx, switch.center());
    wait_until(cx, "it to be off", |cx| {
        !routines(&stand, cx).remove(0).is_on
    });
    assert!(
        !cx.update(|window, cx| window.has_active_dialog(cx)),
        "the switch opens nothing"
    );
    pass(UNTIL_IT_STANDS, cx);
    click_on(cx, switch.center());
    wait_until(cx, "it to be on", |cx| routines(&stand, cx).remove(0).is_on);
    pass(UNTIL_IT_STANDS, cx);
    let row = ids::routine(routine.id);
    for key in ["tab", "home", "down"].into_iter().cycle().take(90) {
        if has_focus(cx, row.clone()) {
            break;
        }
        press(cx, key);
    }
    assert!(
        has_focus(cx, row),
        "the keyboard never reached the schedule"
    );
    press(cx, "enter");
    frame(cx);
    assert!(bounds(cx, ids::NEW_TASK_DAYS).is_some());
    assert!(bounds(cx, ids::NEW_TASK_START).is_none(), "it stays one");
    let told = told_in_the_form(cx).unwrap();
    assert!(told.starts_with("Next run: "), "{told}");
    press(cx, "end");
    cx.simulate_input(" and licences");
    press(cx, "enter");
    wait_until(cx, "the words to change", |cx| {
        let text = routines(&stand, cx).remove(0).draft.task.text;
        text.ends_with("and licences")
    });
    assert_eq!(routines(&stand, cx).remove(0).id, routine.id);
}

#[gpui_kit::test]
fn a_schedule_that_is_off_promises_no_run(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let routine = puts_one(&stand, cx);
    let turn = QueueDo::Routine(RoutineDo::Turn(routine.id, false));
    stand
        .cockpit
        .update(cx, |it, cx| it.tells_the_queue(turn, cx));
    wait_until(cx, "it to be off", |cx| {
        !routines(&stand, cx).remove(0).is_on
    });
    cx.update(|window, cx| new_task::reschedule(&stand.cockpit, routine.id, window, cx));
    frame(cx);
    assert!(bounds(cx, ids::NEW_TASK_DAYS).is_some());
    let told = told_in_the_form(cx).unwrap_or_default();
    assert!(!told.contains("run: "), "{told}");
}

#[gpui_kit::test]
fn a_schedule_taken_out_by_mistake_comes_back(cx: &mut TestAppContext) {
    let (stand, cx) = paused_queue(cx);
    let routine = puts_one(&stand, cx);
    let leaves = |cx: &mut VisualTestContext| {
        let cockpit = &stand.cockpit;
        cockpit.read_with(cx, |it, _| it.is_leaving_its_schedule(routine.id))
    };
    stand
        .cockpit
        .update(cx, |it, cx| it.takes_off_the_schedule(routine.id, cx));
    frame(cx);
    assert!(leaves(cx));
    wait_until(cx, "it to be off at once, whatever comes after", |cx| {
        !routines(&stand, cx).remove(0).is_on
    });
    stand
        .cockpit
        .update(cx, |it, cx| it.takes_off_the_schedule(routine.id, cx));
    pass(UNTIL_IT_STANDS, cx);
    let undo = bounds(cx, ids::routine_undo(routine.id)).unwrap();
    click_on(cx, undo.center());
    assert!(!leaves(cx));
    wait_until(cx, "it to be on again", |cx| {
        routines(&stand, cx).remove(0).is_on
    });

    let turn = QueueDo::Routine(RoutineDo::Turn(routine.id, false));
    stand
        .cockpit
        .update(cx, |it, cx| it.tells_the_queue(turn, cx));
    wait_until(cx, "it to be off", |cx| {
        !routines(&stand, cx).remove(0).is_on
    });
    stand.cockpit.update(cx, |it, cx| {
        it.takes_off_the_schedule(routine.id, cx);
        it.keeps_its_schedule(routine.id, cx);
    });
    pass(UNTIL_IT_STANDS, cx);
    assert!(
        !routines(&stand, cx).remove(0).is_on,
        "what was off stays off"
    );
}

#[gpui_kit::test]
fn schedules_stand_under_the_tasks_at_every_width_and_the_rest_is_folded(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let now = time::now();
    let all: Vec<Routine> = (0..6)
        .map(|at| {
            let draft = nine(&format!("{TEXT} {at}"), harbor.id);
            Routine::new(RoutineId::new(), draft, now)
        })
        .collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor.clone()))];
    events.extend(
        all.iter()
            .cloned()
            .map(Arc::new)
            .map(BusEvent::QueueRoutine),
    );
    let draft = QueueDraft::new(harbor.id, "Receipts");
    let task = ade_core::QueuedTask::new(draft, 0, now);
    events.push(BusEvent::QueueTask(Arc::new(task.clone())));
    feed(&shell, cx, events);
    pass(UNTIL_IT_STANDS, cx);
    for width in WIDTHS {
        cx.simulate_resize(size(px(width), px(900.)));
        frame(cx);
        let task = bounds(cx, ids::queue_task(task.id)).unwrap();
        let rows: Vec<_> = all[..4]
            .iter()
            .map(|it| bounds(cx, ids::routine(it.id)).unwrap())
            .collect();
        let heading = bounds(cx, ids::home_section("routines")).unwrap();
        let add = bounds(cx, ids::QUEUE_ADD).unwrap();
        assert!(task.bottom() <= add.top(), "{width}");
        assert!(add.bottom() <= heading.top(), "{width}");
        assert!(heading.bottom() <= rows[0].top(), "{width}");
        assert!(rows.windows(2).all(|two| two[0].bottom() <= two[1].top()));
        assert!(rows.iter().all(|row| row.right() <= px(width)), "{width}");
        for routine in &all[..4] {
            let switch = bounds(cx, ids::routine_switch(routine.id)).unwrap();
            let row = bounds(cx, ids::routine(routine.id)).unwrap();
            assert!(switch.left() >= row.left(), "{width} {switch:?} {row:?}");
        }
        assert!(bounds(cx, ids::routine(all[4].id)).is_none(), "folded");
    }
}

#[gpui_kit::test]
fn a_finding_is_read_in_the_morning(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let now = time::now();
    let routine = Routine::new(RoutineId::new(), nine(TEXT, harbor.id), now);
    let mut run = routine.puts(routine.draft.task.clone(), now, 0, now);
    (run.step, run.ended_at) = (QueueStep::Done, Some(now));
    run.session_id = Some(SessionId::new());
    let found = Notice::ChangedNothing(Some("Two packages have known holes.".to_owned()));
    let missed = routine.skips(QueueReason::Missed(3), now, 1, now);
    let morning = |task: &ade_core::QueuedTask, outcome, notices| {
        BusEvent::QueueMorning(Arc::new(Morning {
            task: task.id,
            outcome,
            reason: task.reason.clone(),
            proof: None,
            notices,
            cost: Cost::default(),
            stretches: Vec::new(),
            made_at: now,
        }))
    };
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        morning(&run, Outcome::NotProven, vec![found]),
        morning(&missed, Outcome::Skipped, Vec::new()),
        BusEvent::QueueTask(Arc::new(run.clone())),
        BusEvent::QueueTask(Arc::new(missed.clone())),
    ];
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(WIDTHS[0]), px(900.)));
    pass(UNTIL_IT_STANDS, cx);
    for (task, words) in [
        (&run, "Two packages have known holes."),
        (&missed, "Skipped 3 times"),
    ] {
        let row = ids::queue_over(task.id);
        cx.update(|window, _| {
            let row = window.find(row);
            let said = row.label().unwrap_or_default();
            assert!(said.contains(words), "{said}");
        });
    }
}

#[gpui_kit::test]
fn a_release_shows_no_schedule_before_its_door_is_open(cx: &mut TestAppContext) {
    as_in_a_release(|| {
        if ade_ui::closed::Part::Schedule.is_open() {
            return;
        }
        let harbor = project("harbor_app");
        let (shell, cx) = open(cx, None);
        bind(&shell, cx);
        let mut draft = nine(TEXT, harbor.id);
        draft.days = RoutineDays::On(Weekday::Mon);
        let routine = Routine::new(RoutineId::new(), draft, time::now());
        let events = vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::QueueRoutine(Arc::new(routine.clone())),
        ];
        feed(&shell, cx, events);
        pass(UNTIL_IT_STANDS, cx);
        assert!(bounds(cx, ids::routine(routine.id)).is_none());
        let form = cockpit(&shell, cx);
        cx.update(|window, cx| new_task::reschedule(&form, routine.id, window, cx));
    });
}
