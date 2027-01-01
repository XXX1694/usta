use std::sync::Arc;

use ade_core::forge::{Followed, Repo};
use ade_core::{
    AgentStatus, BusEvent, Morning, Outcome, Project, QueueStep, QueuedTask, SessionId, time,
};
use ade_words::{Tongue, said_in};
use chrono::TimeDelta;
use gpui_kit::TestAppContext;

use super::night::Slept;
use super::{Desk, RESTED, desk, edited, told};
use crate::home::summary;
use crate::ids;
use crate::shortcuts::CopyMorning;

impl Desk<'_> {
    pub(super) fn summary(&mut self, tongue: Tongue) -> Option<String> {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        self.cx
            .update(|_, cx| said_in(tongue, || summary::text(&cockpit, cx)))
    }

    fn follows(&mut self, session: SessionId, number: u64) {
        let repo = Repo::at("git@github.com:harbor/app.git").unwrap();
        let followed = Followed::found(&repo.pr(number), "usta/rates");
        self.hears(vec![BusEvent::Forge(session, Some(Arc::new(followed)))]);
    }
}

fn proven(morning: BusEvent, task: &QueuedTask) -> BusEvent {
    let BusEvent::QueueMorning(known) = morning else {
        return morning;
    };
    let mut proof = crate::evidence::tests::proof("src/total.rs", true, false);
    proof.session_id = task.session_id.unwrap();
    let morning = Morning {
        proof: Some(proof),
        ..Morning::clone(&known)
    };
    BusEvent::QueueMorning(Arc::new(morning))
}

pub(super) struct Night<'a> {
    pub(super) desk: Desk<'a>,
    pub(super) tasks: Vec<QueuedTask>,
}

pub(super) fn a_night_in_two_projects(cx: &mut TestAppContext) -> Night<'_> {
    time::hold(time::now());
    let mut desk = desk(cx);
    let atlas = Project::new("atlas", "/work/atlas");
    let mut night = Slept::after(9);
    let asks = desk
        .session("Biometric unlock", AgentStatus::NeedsYou)
        .with_project(atlas.id);
    let (done, failed) = (
        (QueueStep::Done, Outcome::Proven),
        (QueueStep::Failed, Outcome::Failed),
    );
    let rates = night.ended(&desk, "Rate limits", done, &[(5, 40)]);
    let rates = proven(rates, &night.tasks[0]);
    let leak = "Open /Users/anna/atlas with sk-ant-api03-abcdefghijklmnopqrstuvwxyz012345";
    let fell = night.ended(&desk, leak, failed, &[(45, 90)]);
    night.tasks[1].project_id = atlas.id;
    let (began, asked) = (night.at(100), night.at(120));
    let task = night.task(&desk, "Biometric unlock", QueueStep::Asked);
    (task.project_id, task.session_id) = (atlas.id, Some(asks.id));
    (task.started_at, task.changed_at) = (Some(began), asked);
    let project = BusEvent::Project(Arc::new(atlas));
    let mut events = vec![project, told(&asks), rates, fell];
    events.extend(night.tasks());
    desk.sleeps_and_returns(night.began, events);
    desk.follows(night.tasks[0].session_id.unwrap(), 12);
    let tasks = night.tasks.clone();
    Night { desk, tasks }
}

const ENGLISH: &str = "harbor_app
- Rate limits: Tests passed. Nothing changed since. https://github.com/harbor/app/pull/12

atlas
- Biometric unlock: Needs you.
- Open ~/atlas with •••: Failed. The agent did not take the task.";

#[gpui_kit::test]
fn the_summary_says_by_project_what_the_ladder_shows_and_no_secret(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let told = desk.summary(Tongue::English).unwrap();
    let (head, projects) = told.split_once("\n\n").unwrap();
    assert_eq!(projects, ENGLISH);
    assert!(head.ends_with(" 1 of 3 are done, 1 checked."), "{head}");
    let sentence = desk.sentence();
    assert!(sentence.contains(head), "as on the screen: {sentence}");
    let row = desk.words_of(&tasks[0]);
    assert!(row.contains("Tests passed"), "{row}");
    for tongue in [Tongue::Russian, Tongue::Kazakh] {
        let told = desk.summary(tongue).unwrap();
        let waits = said_in(tongue, || ade_words::night::waits().to_owned());
        assert!(told.contains(&waits), "{told}");
        assert!(!told.contains("Needs you"), "{told}");
        assert!(told.contains("/pull/12"), "{told}");
        assert!(!told.contains("sk-ant") && !told.contains("anna"), "{told}");
    }
}

#[gpui_kit::test]
fn the_summary_can_still_be_copied_when_everything_was_seen(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let before = desk.summary(Tongue::English);
    let seen = tasks.into_iter().filter(|task| task.step.is_over());
    let seen = seen.map(|mut task| {
        task.seen_at = Some(time::now());
        BusEvent::QueueTask(Arc::new(task))
    });
    desk.hears(seen.collect());
    desk.pass(RESTED);
    assert_eq!(desk.summary(Tongue::English), before);
    let shell = desk.shell.clone();
    desk.cx
        .update(|window, cx| crate::shortcuts::bind(&shell, window, cx));
    desk.cx
        .update(|window, cx| window.dispatch_action(Box::new(CopyMorning), cx));
    desk.pass(1);
    let copied = desk.cx.update(|_, cx| cx.read_from_clipboard()?.text());
    assert_eq!(copied, before);
}

#[gpui_kit::test]
fn a_short_break_after_the_night_takes_nothing_away(cx: &mut TestAppContext) {
    let Night { mut desk, tasks } = a_night_in_two_projects(cx);
    let seen = tasks.into_iter().filter(|task| task.step.is_over());
    let seen = seen.map(|mut task| {
        task.seen_at = Some(time::now());
        BusEvent::QueueTask(Arc::new(task))
    });
    desk.hears(seen.collect());
    let left = time::now() + TimeDelta::minutes(30);
    time::hold(left + TimeDelta::minutes(11));
    desk.sleeps_and_returns(left, Vec::new());
    let told = desk.summary(Tongue::English).unwrap();
    let (head, projects) = told.split_once("\n\n").unwrap();
    assert_eq!(projects, ENGLISH);
    assert_eq!(head, "Lately 1 of 3 are done, 1 checked.");

    let left = left + TimeDelta::hours(30);
    time::hold(left + TimeDelta::minutes(11));
    desk.sleeps_and_returns(left, Vec::new());
    assert_eq!(
        desk.summary(Tongue::English),
        None,
        "a day later it is over"
    );
}

#[gpui_kit::test]
fn a_session_that_ended_meanwhile_is_told_too_and_a_quiet_day_has_nothing(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    assert_eq!(desk.summary(Tongue::English), None);
    let mut ready = desk.session("Rate limits", AgentStatus::ReadyForReview);
    ready.diff.files = 1;
    ready.rested_at = Some(start + TimeDelta::minutes(20));
    time::hold(start + TimeDelta::minutes(200));
    desk.sleeps_and_returns(start, vec![told(&ready), edited(&ready)]);
    assert!(desk.sees(ids::HOME_AWAY_MORE));
    let told = desk.summary(Tongue::English).unwrap();
    assert!(told.starts_with("While you were away."), "{told}");
    assert!(told.contains("\nharbor_app\n- Rate limits: "), "{told}");
}
