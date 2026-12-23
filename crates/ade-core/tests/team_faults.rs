#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use ade_core::{Delivery, EventId, Standing, ToolStatus, TraceKind, WordKind};
use chrono::TimeDelta;
use serde_json::json;

use common::crew::Crew;
use common::turn::by;

fn child(crew: &mut Crew, task: &str) -> EventId {
    crew.launch(json!({ "description": task }))
}

fn nameless(crew: &mut Crew, path: &str) -> EventId {
    let made_up = EventId::new();
    let step = crew.turn.read(path);
    crew.tell(by(made_up, step));
    made_up
}

#[test]
fn a_turn_that_failed_ends_the_main_agent_and_its_next_step_brings_it_back() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    crew.pass(20);
    crew.reports(one, "Added.", None);
    crew.pass(5);
    let fault = crew.turn.event(TraceKind::Error, "Claude is overloaded");
    crew.tell(fault);
    crew.pass(3_600);
    let picture = crew.picture();
    assert_eq!(picture.main.standing(), Standing::Failed);
    assert_eq!(picture.main.fault(), Some("Claude is overloaded"));
    assert!(picture.is_over());
    assert_eq!(picture.took(), TimeDelta::seconds(28));

    crew.reads(None, "a.rs");
    assert_eq!(crew.picture().main.standing(), Standing::Works);
    let remark = crew.turn.event(TraceKind::Error, "An unknown model");
    crew.tell(remark);
    assert!(crew.picture().main.is_open(), "a remark ends no turn");
}

#[test]
fn agents_the_turn_waits_for_are_nobody_twice_while_they_work() {
    let mut crew = Crew::asked("Three at once");
    let tasks = ["Add sub", "Add mul", "Add div"];
    let launches = tasks.map(|task| crew.waited_for(task));
    crew.pass(2);
    let working = ["a.rs", "b.rs", "c.rs"].map(|path| nameless(&mut crew, path));
    crew.pass(2);

    let picture = crew.picture();
    let told: Vec<&str> = picture.members.iter().map(|it| it.task()).collect();
    assert_eq!(told, tasks);
    assert_eq!(picture.at_work(), 3);
    assert_eq!(picture.main.waits_for().len(), 3);
    assert!(picture.members.iter().all(|it| it.is_one_of_several()));
    assert!(picture.member(working[1]).is_some(), "its steps are kept");

    let card = crew.asks(working[1], None);
    let picture = crew.picture();
    assert_eq!(picture.members.len(), 4, "whoever asks is seen");
    assert_eq!(picture.at_work(), 2);
    assert_eq!(picture.main.waits_for().len(), 3);
    let asks = picture.members.iter().filter(|it| !it.asks().is_empty());
    assert_eq!(asks.count(), 1);

    let mut allowed = card;
    allowed.finished_at = Some(crew.now());
    crew.tell(allowed);
    crew.pass(4);
    crew.reports(working[0], "Added.", None);
    assert_eq!(crew.picture().at_work(), 2, "one of the three is done");
    crew.comes_back(&launches[0], "Added.");
    assert_eq!(crew.picture().at_work(), 2);
}

#[test]
fn an_agent_woken_hours_later_does_not_make_the_team_work_for_hours() {
    let mut crew = Crew::asked("Add sub");
    let one = child(&mut crew, "Add sub");
    crew.pass(60);
    crew.reports(one, "Added.", None);
    crew.pass(4 * 3_600);
    crew.prompt("And refuse a negative one");
    let back = crew.now();
    crew.pass(2);
    crew.writes(None, ("maker", Some(one)), Delivery::Woke);
    crew.pass(18);
    crew.reports(one, "Refused.", None);

    let picture = crew.picture().at_rest();
    assert_eq!(picture.took(), TimeDelta::seconds(62 + 22));
    let long = picture.main.spans().iter().find(|span| {
        let until = span.until.unwrap_or(picture.at);
        until - span.from > TimeDelta::minutes(2)
    });
    assert_eq!(long, None, "nobody worked through the break");
    assert!(picture.main.spans().iter().any(|span| span.from == back));
}

#[test]
fn one_failure_is_told_once_in_its_own_words() {
    let mut crew = Crew::asked("Add sub");
    let one = child(&mut crew, "Add sub");
    crew.pass(5);
    let fault = crew.turn.event(TraceKind::Error, "Claude is overloaded");
    crew.tell(by(one, fault));
    crew.pass(1);
    let note = "Agent \"One\" failed: API Error: 529 Overloaded";
    crew.reports_as(one, note, "API Error", Some(41_000));
    let picture = crew.picture();
    let member = &picture.members[0];
    assert_eq!(member.standing(), Standing::Failed);
    assert_eq!(member.fault(), Some("Claude is overloaded"));
    assert_eq!(member.failures().len(), 1);
    assert_eq!(member.toll().unwrap().tokens, 41_000);
    let told = picture
        .words
        .iter()
        .filter(|word| word.kind != WordKind::Task);
    assert_eq!(told.count(), 1);
}

#[test]
fn an_agent_with_a_long_command_stays_in_its_team() {
    let mut crew = Crew::asked("Build it");
    let one = child(&mut crew, "Build all");
    crew.pass(5);
    crew.runs(Some(one), "make world");
    crew.pass(20 * 60);
    crew.prompt("And the docs meanwhile");
    crew.pass(2);
    child(&mut crew, "Write the docs");
    let picture = crew.picture();
    let told: Vec<&str> = picture.members.iter().map(|it| it.task()).collect();
    assert_eq!(told, ["Build all", "Write the docs"]);
}

#[test]
fn agents_the_person_stopped_are_nobody_twice_either() {
    let mut crew = Crew::asked("Three at once");
    let launches = ["Add sub", "Add mul", "Add div"].map(|task| crew.waited_for(task));
    crew.pass(2);
    let working = ["a.rs", "b.rs", "c.rs"].map(|path| nameless(&mut crew, path));
    crew.pass(2);
    let left = crew.picture().at_rest();
    assert_eq!(left.members.len(), 3, "nobody told how they ended");
    assert!(
        left.members
            .iter()
            .all(|it| it.standing() == Standing::Left)
    );

    crew.reports(working[0], "Added.", None);
    for launch in launches {
        let stopped = crew
            .turn
            .launch(&launch.summary, ToolStatus::Failed, Some("Interrupted"));
        let mut over = launch.with_payload(stopped.payload);
        over.finished_at = Some(crew.now());
        crew.tell(over);
    }
    let picture = crew.picture().at_rest();
    let count = |wanted: Standing| {
        let all = picture.members.iter().map(|it| it.standing());
        all.filter(|it| *it == wanted).count()
    };
    assert_eq!(
        count(Standing::Left),
        0,
        "whoever worked is among the stopped"
    );
    assert_eq!((count(Standing::Done), picture.stopped()), (1, 2));
}
