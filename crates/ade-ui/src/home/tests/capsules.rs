use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, QueueDraft, QueuedTask, Routine, RoutineDays, RoutineDraft, RoutineId,
    TaskSession, time,
};
use chrono::{NaiveTime, TimeDelta};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, px, size as sized};

use super::{Desk, RESTED, desk, edited, told};
use crate::cockpit::HomeKey;
use crate::ids;
use crate::tokens::{home, island};

const MOST_IN_A_FRAME: f32 = 0.35;

fn in_the_queue(desk: &Desk<'_>, many: u32) -> Vec<BusEvent> {
    let task = |at| {
        let draft = QueueDraft::new(desk.project.id, format!("Task {at}"));
        BusEvent::QueueTask(Arc::new(QueuedTask::new(draft, at, time::now())))
    };
    (0..many).map(task).collect()
}

fn on_a_schedule(desk: &Desk<'_>, many: usize) -> Vec<BusEvent> {
    let routine = |at| {
        let draft = RoutineDraft {
            task: QueueDraft::new(desk.project.id, format!("Look {at}")),
            days: RoutineDays::Weekdays,
            clock: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        };
        let routine = Routine::new(RoutineId::new(), draft, time::now());
        BusEvent::QueueRoutine(Arc::new(routine))
    };
    (0..many).map(routine).collect()
}

fn top(desk: &mut Desk<'_>, name: &'static str) -> Option<Pixels> {
    let id = ids::home_section(name);
    let found = |window: &gpui_kit::Window| Some(window.try_find(id)?.bounds().top());
    desk.cx.update(|window, _| found(window))
}

fn said_in(desk: &mut Desk<'_>, name: &'static str) -> Vec<String> {
    let id = ids::home_section(name);
    desk.cx.update(|window, _| {
        let drawn = texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&id));
        own.map(|text| text.text().to_owned()).collect()
    })
}

fn ready(session: &TaskSession) -> TaskSession {
    let mut ready = session.clone();
    ready.agent_status = AgentStatus::ReadyForReview;
    ready.diff.files = 1;
    ready
}

#[gpui_kit::test]
fn a_queue_without_anything_ready_stands_under_its_own_capsule(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let tasks = in_the_queue(&desk, 3);
    desk.hears([told(&works)].into_iter().chain(tasks).collect());
    desk.pass(RESTED);
    let lanes = [HomeKey::NeedsYou, HomeKey::Working].map(HomeKey::name);
    let lanes = lanes.map(|lane| top(&mut desk, lane));
    assert!(
        lanes[0].is_some(),
        "an empty lane of who waits keeps its name"
    );
    assert_eq!(top(&mut desk, HomeKey::Review.name()), None);
    assert_eq!(top(&mut desk, "queue"), lanes[1], "it heads its lane");
    assert_eq!(said_in(&mut desk, "queue")[0], "3");
}

#[gpui_kit::test]
fn the_first_that_is_ready_moves_the_queue_down_without_a_jump(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let stays = desk.session("Rename it", AgentStatus::Working);
    let tasks = in_the_queue(&desk, 2);
    let known = [told(&works), told(&stays)].into_iter();
    desk.hears(known.chain(tasks).collect());
    desk.pass(RESTED);
    let beside = |desk: &mut Desk<'_>| {
        let id = ids::home_card(stays.id);
        desk.cx.update(|window, _| window.find(id).bounds().top())
    };
    let mut neighbour = beside(&mut desk);
    let heads = top(&mut desk, "queue").unwrap();
    let done = ready(&works);
    desk.hears(vec![told(&done), edited(&done)]);
    let whole = home::CAPSULE.px() + home::ISLAND.px() + island::GAP * 2. + home::OVER_A_CAPSULE;
    let (mut was, mut seen) = (top(&mut desk, "queue").unwrap(), 0);
    assert!(was - heads <= whole * MOST_IN_A_FRAME, "{heads:?} {was:?}");
    for _ in 0..RESTED {
        desk.pass(1);
        let now = top(&mut desk, "queue").unwrap();
        assert!(now >= was, "it never turns back: {was:?} {now:?}");
        assert!(now - was <= whole * MOST_IN_A_FRAME, "{was:?} {now:?}");
        if let Some(ready) = top(&mut desk, HomeKey::Review.name()) {
            assert_eq!(ready, heads, "the capsule stands where it will stay");
            seen += 1;
        }
        let next_to_it = beside(&mut desk);
        assert!(
            neighbour - next_to_it <= whole * MOST_IN_A_FRAME,
            "who still works moves up by steps: {neighbour:?} {next_to_it:?}"
        );
        (was, neighbour) = (now, next_to_it);
    }
    assert!(seen > RESTED / 2);
    assert!((was - heads - whole).abs() < px(1.), "{heads:?} {was:?}");
}

#[gpui_kit::test]
fn what_ended_meanwhile_has_no_empty_capsule_over_it(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let mut done = ready(&desk.session("Rate limits", AgentStatus::Idle));
    done.rested_at = Some(start + TimeDelta::minutes(20));
    desk.is_away(start, 200);
    desk.hears(vec![told(&works), told(&done), edited(&done)]);
    desk.comes_back();
    assert_eq!(top(&mut desk, HomeKey::Review.name()), None);
    let working = top(&mut desk, HomeKey::Working.name());
    assert_eq!(top(&mut desk, HomeKey::Away.name()), working);
}

#[gpui_kit::test]
fn lanes_that_go_on_below_are_cut_by_a_hairline(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    desk.hears(vec![told(&works)]);
    desk.pass(RESTED);
    assert!(!desk.sees(ids::HOME_GOES_ON), "all of it is seen");
    let more = in_the_queue(&desk, 6);
    let more = more.into_iter().chain(on_a_schedule(&desk, 4));
    desk.hears(more.collect());
    desk.cx.simulate_resize(sized(px(1440.), px(640.)));
    desk.pass(RESTED);
    assert!(desk.sees(ids::HOME_GOES_ON));
    let line = desk
        .cx
        .update(|window, _| window.find(ids::HOME_GOES_ON).bounds());
    let lanes = desk
        .cx
        .update(|window, _| window.find(ids::HOME_SCROLL).bounds());
    assert_eq!(line.bottom(), lanes.bottom());
    desk.cx.simulate_resize(sized(px(1440.), px(1600.)));
    desk.pass(RESTED);
    assert!(!desk.sees(ids::HOME_GOES_ON));
}
