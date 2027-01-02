use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Cost, Morning, Notice, Outcome, QueueDraft, QueueStep, QueuedTask,
    SessionId, Stretch, TaskSession, time,
};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size as sized};

use super::{Desk, RESTED, desk, told};
use crate::cockpit::HomeKey;
use crate::ids;
use crate::tokens::{home, island, night as tokens_night};

pub(super) struct Slept {
    pub(super) began: DateTime<Utc>,
    pub(super) tasks: Vec<QueuedTask>,
}

impl Slept {
    pub(super) fn after(hours: i64) -> Self {
        Self {
            began: time::now() - TimeDelta::hours(hours),
            tasks: Vec::new(),
        }
    }

    pub(super) fn at(&self, minutes: i64) -> DateTime<Utc> {
        self.began + TimeDelta::minutes(minutes)
    }

    pub(super) fn task(&mut self, desk: &Desk<'_>, text: &str, step: QueueStep) -> &mut QueuedTask {
        let position = u32::try_from(self.tasks.len()).unwrap();
        let draft = QueueDraft::new(desk.project.id, text);
        let mut task = QueuedTask::new(draft, position, self.began);
        (task.step, task.session_id) = (step, Some(SessionId::new()));
        self.tasks.push(task);
        self.tasks.last_mut().unwrap()
    }

    pub(super) fn ended(
        &mut self,
        desk: &Desk<'_>,
        text: &str,
        (step, outcome): (QueueStep, Outcome),
        runs: &[(i64, i64)],
    ) -> BusEvent {
        let stretches = runs.iter().enumerate().map(|(at, (from, to))| Stretch {
            began_at: self.at(*from),
            ended_at: self.at(*to),
            is_after_a_limit: at > 0,
        });
        let stretches: Vec<Stretch> = stretches.collect();
        let ended = stretches.last().map_or(self.at(200), |run| run.ended_at);
        let task = self.task(desk, text, step);
        task.started_at = stretches.first().map(|run| run.began_at);
        (task.ended_at, task.changed_at) = (Some(ended), ended);
        BusEvent::QueueMorning(Arc::new(Morning {
            task: task.id,
            outcome,
            reason: None,
            proof: None,
            notices: Vec::new(),
            cost: Cost {
                seconds: 54 * 60,
                dollars: Some(2.8),
                ..Cost::default()
            },
            stretches,
            made_at: ended,
        }))
    }

    pub(super) fn tasks(&self) -> Vec<BusEvent> {
        let tasks = self.tasks.iter().cloned();
        tasks.map(|it| BusEvent::QueueTask(Arc::new(it))).collect()
    }
}

impl Desk<'_> {
    pub(super) fn sleeps_and_returns(&mut self, from: DateTime<Utc>, events: Vec<BusEvent>) {
        let now = time::now();
        let shell = &self.shell;
        let cockpit = shell.read_with(self.cx, |shell, _| shell.cockpit().clone());
        time::hold(from);
        cockpit.update(self.cx, |cockpit, cx| {
            cockpit.leaves(cx);
        });
        time::hold(now);
        self.hears(events);
        cockpit.update(self.cx, |cockpit, cx| cockpit.comes_back(cx));
        self.pass(RESTED);
    }

    pub(super) fn words_of(&mut self, task: &QueuedTask) -> String {
        let row = ids::queue_over(task.id);
        self.cx.update(|window, _| {
            let drawn = texts(window);
            let own = drawn.iter().filter(|text| text.path().contains(&row));
            let own: Vec<&str> = own.map(|text| text.text()).collect();
            own.join("|")
        })
    }
}

pub(super) fn a_night(cx: &mut TestAppContext) -> (Desk<'_>, Slept, [TaskSession; 2]) {
    time::hold(time::now());
    let mut desk = desk(cx);
    let mut night = Slept::after(9);
    let works = desk.session("Uneven splits", AgentStatus::Working);
    let asks = desk.session("Biometric unlock", AgentStatus::NeedsYou);
    let done = (QueueStep::Done, Outcome::NotProven);
    let failed = (QueueStep::Failed, Outcome::Failed);
    let mut events = vec![told(&works), told(&asks)];
    events.push(night.ended(&desk, "Second", done, &[(80, 100), (150, 200)]));
    events.push(night.ended(&desk, "First", failed, &[(5, 70)]));
    let (began, asked) = (night.at(210), night.at(240));
    let task = night.task(&desk, "Uneven splits", QueueStep::Working);
    (task.session_id, task.started_at) = (Some(works.id), Some(began));
    let task = night.task(&desk, "Biometric unlock", QueueStep::Asked);
    (task.session_id, task.started_at) = (Some(asks.id), Some(began));
    task.changed_at = asked;
    events.extend(night.tasks());
    let from = night.began;
    desk.sleeps_and_returns(from, events);
    (desk, night, [works, asks])
}

#[gpui_kit::test]
fn the_night_is_a_ladder_in_the_order_of_time(cx: &mut TestAppContext) {
    let (mut desk, night, [works, asks]) = a_night(cx);
    let order = [1, 0, 2, 3].map(|at| ids::queue_over(night.tasks[at].id));
    let tops = order.map(|row| desk.top_of(row));
    assert!(tops.is_sorted_by(|one, next| one < next), "{tops:?}");
    let apart = tops.windows(2).map(|two| two[1] - two[0]);
    let row = tokens_night::ROW.px();
    assert!(
        apart.into_iter().all(|apart| (apart - row).abs() < px(0.6)),
        "the night is one sheet, no row has a frame of its own: {tops:?}"
    );
    let question = desk.top_of(ids::session_menu("home", asks.id));
    assert!(tops[3] < question, "the question stands right under it");
    assert!(
        !desk.sees(ids::home_card(works.id)),
        "who works is told in the ladder"
    );
    let lane = ids::home_lane(HomeKey::Working.name());
    let lane = desk.cx.update(|window, _| window.find(lane).bounds());
    let alone = home::CAPSULE.px() + island::GAP;
    assert_eq!(
        lane.size.height, alone,
        "and its lane holds its capsule alone"
    );
    let words = desk.words_of(&night.tasks[3]);
    assert!(words.contains("Waiting since "), "{words}");
}

#[gpui_kit::test]
fn a_task_of_the_night_unfolds_in_its_place(cx: &mut TestAppContext) {
    let (mut desk, night, _) = a_night(cx);
    let first = night.tasks[1].clone();
    let next = ids::queue_over(night.tasks[0].id);
    assert!(!desk.words_of(&first).contains("$2.80"));
    let was = desk.top_of(next.clone());
    desk.click(ids::queue_over(first.id));
    desk.pass(RESTED);
    let words = desk.words_of(&first);
    assert!(words.contains("$2.80"), "{words}");
    assert!(desk.top_of(next.clone()) > was);
    let under_the_words = desk.cx.update(|window, _| {
        let words = window.find(ids::queue_over_told(first.id)).bounds();
        let words = words.scale(window.scale_factor());
        let narrow = window.painted_quads().into_iter();
        let narrow = narrow.filter(|quad| quad.bounds.size.width < words.size.width);
        narrow.filter(|quad| quad.bounds.intersects(&words)).count()
    });
    assert_eq!(under_the_words, 0, "no line of the night crosses the words");
    desk.click(ids::queue_over(first.id));
    desk.pass(RESTED);
    assert_eq!(desk.top_of(next), was);
}

fn with_a_secret(event: BusEvent) -> BusEvent {
    let BusEvent::QueueMorning(mut morning) = event else {
        return event;
    };
    let files = vec!["api/.env".to_owned()];
    Arc::make_mut(&mut morning).notices = vec![Notice::PrivateFiles(files)];
    BusEvent::QueueMorning(morning)
}

#[gpui_kit::test]
fn a_low_window_keeps_the_news_of_the_night_and_folds_the_rest(cx: &mut TestAppContext) {
    time::hold(time::now());
    let mut desk = desk(cx);
    desk.cx.simulate_resize(sized(px(880.), px(640.)));
    let mut night = Slept::after(9);
    let asks = desk.session("Biometric unlock", AgentStatus::NeedsYou);
    let proven = (QueueStep::Done, Outcome::Proven);
    let stopped = (QueueStep::Stopped, Outcome::Stopped);
    let skipped = (QueueStep::Skipped, Outcome::Skipped);
    let mut events = vec![told(&asks)];
    events.push(night.ended(&desk, "Rate limits", proven, &[(5, 40)]));
    events.push(with_a_secret(night.ended(
        &desk,
        "Widget",
        proven,
        &[(45, 90)],
    )));
    events.push(night.ended(&desk, "Completions", stopped, &[(95, 120)]));
    events.push(night.ended(&desk, "Nushell", skipped, &[]));
    events.extend(night.tasks());
    let from = night.began;
    desk.sleeps_and_returns(from, events);
    let rows = [0, 1, 2, 3].map(|at| ids::queue_over(night.tasks[at].id));
    let seen = rows.clone().map(|row| desk.sees(row));
    assert_eq!(seen, [false, true, false, false]);
    let words = desk.words_of(&night.tasks[1]);
    assert!(words.contains(".env in a commit"), "{words}");
    desk.click(ids::home_more("night"));
    desk.pass(RESTED);
    assert_eq!(rows.map(|row| desk.sees(row)), [true; 4]);
}

#[gpui_kit::test]
fn a_good_night_never_folds_into_hours_over_nothing(cx: &mut TestAppContext) {
    time::hold(time::now());
    let mut desk = desk(cx);
    desk.cx.simulate_resize(sized(px(880.), px(640.)));
    let mut night = Slept::after(9);
    let good = (QueueStep::Done, Outcome::Proven);
    let names = ["First", "Second", "Third"];
    let ended = names.iter().zip([5, 100, 200]);
    let ended = ended.map(|(name, at)| night.ended(&desk, name, good, &[(at, at + 60)]));
    let mut events: Vec<BusEvent> = ended.collect();
    events.extend(night.tasks());
    let from = night.began;
    desk.sleeps_and_returns(from, events);
    let rows = night.tasks.iter().map(|task| ids::queue_over(task.id));
    assert!(rows.into_iter().all(|row| desk.sees(row)));
}

#[gpui_kit::test]
fn one_task_alone_needs_no_scale(cx: &mut TestAppContext) {
    time::hold(time::now());
    let mut desk = desk(cx);
    let mut night = Slept::after(9);
    let done = (QueueStep::Done, Outcome::NotProven);
    let mut events = vec![night.ended(&desk, "Alone", done, &[(5, 70)])];
    events.extend(night.tasks());
    let from = night.began;
    desk.sleeps_and_returns(from, events);
    let alone = &night.tasks[0];
    assert!(desk.sees(ids::queue_over(alone.id)), "a row as before");
    let words = desk.words_of(alone);
    assert!(words.split('|').count() >= 3, "and what it took: {words}");
    assert!(desk.sees(ids::home_section(HomeKey::Away.name())));
}

fn proven_for(session: &TaskSession) -> BusEvent {
    let mut proof = crate::evidence::tests::proof("src/total.rs", true, false);
    proof.session_id = session.id;
    BusEvent::Proof(Arc::new(proof))
}

#[gpui_kit::test]
fn a_reverted_edit_updates_the_night_ladder_and_its_summary(cx: &mut TestAppContext) {
    time::hold(time::now());
    let mut desk = desk(cx);
    let first = desk.session("First", AgentStatus::ReadyForReview);
    let second = desk.session("Second", AgentStatus::ReadyForReview);
    let mut night = Slept::after(9);
    let done = (QueueStep::Done, Outcome::Proven);
    let mut events = vec![told(&first), told(&second), proven_for(&first)];
    events.push(night.ended(&desk, "First", done, &[(5, 40)]));
    night.tasks.last_mut().unwrap().session_id = Some(first.id);
    events.push(night.ended(&desk, "Second", done, &[(45, 90)]));
    night.tasks.last_mut().unwrap().session_id = Some(second.id);
    events.extend(night.tasks());
    let from = night.began;
    desk.sleeps_and_returns(from, events);
    let before = desk.words_of(&night.tasks[0]);
    assert!(before.contains("Finished, the checks passed"), "{before}");
    let summary = desk.sentence();
    assert!(summary.contains("all 2 are done and checked"), "{summary}");

    time::hold(time::now() + TimeDelta::seconds(5));
    let cockpit = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.cockpit().clone());
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.a_person_reverted(first.id, cx);
    });
    desk.pass(RESTED);
    let after = desk.words_of(&night.tasks[0]);
    assert!(after.contains("Not checked"), "{after}");
    let sibling = desk.words_of(&night.tasks[1]);
    assert!(sibling.contains("Finished, the checks passed"), "{sibling}");
    let summary = desk.sentence();
    assert!(summary.contains("2 of 2 are done, 1 checked"), "{summary}");

    desk.cx.simulate_resize(sized(px(880.), px(640.)));
    desk.pass(RESTED);
    let narrow = desk.words_of(&night.tasks[0]);
    assert!(narrow.contains("Not checked"), "{narrow}");
}

#[gpui_kit::test]
fn in_the_morning_the_capsule_says_no_second_number(cx: &mut TestAppContext) {
    let (mut desk, _night, [_, asks]) = a_night(cx);
    let sentence = desk.sentence();
    assert!(
        sentence.starts_with("Two need you"),
        "the sentence counts the step that fell too: {sentence}"
    );
    let needs = ids::home_section(HomeKey::NeedsYou.name());
    let count = desk.cx.update(|window, _| {
        let drawn = gpui_kit::base::test_support::texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&needs));
        own.map(|text| text.text().to_owned()).collect::<Vec<_>>()
    });
    assert_eq!(
        count,
        Vec::<String>::new(),
        "the step that fell lies in the ladder, so the capsule says no number beside the sentence"
    );
    assert!(desk.sees(ids::session_menu("home", asks.id)));
    let strip = desk.cx.update(|window, _| {
        window
            .try_find(ids::TITLE_WAITING)
            .and_then(|it| it.label().map(ToString::to_string))
    });
    assert_eq!(
        strip.as_deref(),
        Some("1 needs you"),
        "the strip counts the sessions, not the steps of the night"
    );
}
