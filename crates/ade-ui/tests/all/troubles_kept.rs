use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, Cause, Limit, PlanUsage, Project, TaskSession, TraceKind, TracePayload,
    Trouble, time,
};
use ade_ui::cockpit::HomeKey;
use ade_ui::storage::rested;
use ade_ui::{Shell, ids};
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::failing::{headline, offers, shows};
use crate::support::wakeups::let_cards_rest;
use crate::support::{self, feed, frame, open, open_session, project, trace};

fn limited(harbor: &Project, minutes: i64) -> TaskSession {
    let mut session = support::session(harbor, "Fix the total", AgentStatus::NeedsYou);
    let resets = time::now() + TimeDelta::minutes(minutes);
    session.trouble = Some(
        Trouble::new(Cause::Limit(Limit::FiveHour))
            .cutting_short(true)
            .resetting(Some(resets)),
    );
    session
}

fn listed(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    harbor: Project,
    session: &TaskSession,
) {
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    feed(shell, cx, events);
    open_session(shell, cx, session.id);
}

#[gpui_kit::test]
fn a_waiting_limit_wakes_the_window_once_a_minute(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let session = limited(&harbor, 90);
    listed(&shell, cx, harbor, &session);
    assert_eq!(headline(cx), "Your 5-hour limit is used up");

    let woken = Rc::new(Cell::new(0));
    let counted = woken.clone();
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    let _watching =
        cx.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    for _ in 0..180 {
        cx.executor().advance_clock(Duration::from_secs(1));
        frame(cx);
    }
    assert!((1..=4).contains(&woken.get()), "{} times", woken.get());
}

#[gpui_kit::test]
fn the_reason_stands_once_and_stays_in_the_story_afterwards(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut session = limited(&harbor, 90);
    listed(&shell, cx, harbor, &session);
    let said = trace(&session, TraceKind::Prompt, "Fix the total").finished();
    let failed = trace(&session, TraceKind::Error, "Plan limit used up")
        .with_payload(TracePayload::Text {
            text: "You've hit your session limit".to_owned(),
        })
        .finished();
    let row = ids::timeline_row(failed.id);
    let events = [said, failed].map(|event| BusEvent::Trace(Arc::new(event)));
    feed(&shell, cx, events.to_vec());
    assert!(!shows(row.clone(), cx), "the notice says it already");

    session.trouble = None;
    session.agent_status = AgentStatus::Idle;
    session.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(session))]);
    let_cards_rest(cx);
    assert!(shows(row, cx));
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn a_turn_cut_by_the_end_of_usta_is_not_called_done(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut session = support::session(&harbor, "Fix the total", AgentStatus::Working);
    session.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
    let session = rested(session);
    assert_eq!(session.agent_status, AgentStatus::Failed);
    assert_eq!(
        session.activity.as_deref(),
        Some("Usta closed while it worked")
    );
    listed(&shell, cx, harbor, &session);
    assert_eq!(headline(cx), "Usta closed while the agent worked");
    assert_eq!(offers(cx), "Continue");
}

#[gpui_kit::test]
fn a_turn_that_was_cut_needs_the_person_until_it_goes_on_or_is_archived(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = support::cockpit(&shell, cx);
    let (harbor, atlas) = (project("harbor_app"), project("atlas_web"));
    let cut = rested(support::session(
        &harbor,
        "Fix the total",
        AgentStatus::Working,
    ));
    let done = rested(support::session(&atlas, "Sticky header", AgentStatus::Idle));
    let feed_all = |sessions: &[&TaskSession], cx: &mut VisualTestContext| {
        let events = sessions
            .iter()
            .map(|session| BusEvent::Session(Arc::new(TaskSession::clone(session))))
            .collect();
        support::feed(&shell, cx, events);
    };
    let projects = [&harbor, &atlas].map(|project| BusEvent::Project(Arc::new(project.clone())));
    support::feed(&shell, cx, projects.into());
    feed_all(&[&cut, &done], cx);
    let needs = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            let state = cockpit.state();
            let listed: Vec<String> = state
                .on_home()
                .into_iter()
                .filter(|session| HomeKey::of(session) == HomeKey::NeedsYou)
                .map(|session| session.title.clone())
                .collect();
            (state.needs_you_count(), listed)
        })
    };
    assert_eq!(needs(cx), (1, vec!["Fix the total".to_owned()]));
    let quiet = cockpit.read_with(cx, |cockpit, _| cockpit.state().quiet_projects().len());
    assert_eq!(quiet, 1, "it is not listed twice");
    cockpit.update(cx, |cockpit, cx| cockpit.open_next_pending(cx));
    let shown = cockpit.read_with(cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(shown, Some(cut.id), "the counter leads there");

    let other = rested(support::session(&atlas, "Dark mode", AgentStatus::Working));
    feed_all(&[&other], cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_next_pending(cx));
    let shown = cockpit.read_with(cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(shown, Some(other.id), "and then to the next one");
    cockpit.update(cx, |cockpit, cx| {
        cockpit.archive_session(other.id, true, cx);
        cockpit.archive_session(cut.id, true, cx);
    });
    assert_eq!(needs(cx), (0, Vec::new()));
    let mut goes_on = cut.clone();
    goes_on.agent_status = AgentStatus::Working;
    goes_on.trouble = None;
    feed_all(&[&goes_on], cx);
    assert_eq!(needs(cx), (0, Vec::new()));
}

#[gpui_kit::test]
fn a_turn_cut_long_ago_does_not_need_the_person_any_more(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = support::cockpit(&shell, cx);
    let harbor = project("harbor_app");
    let ago = |title: &str, hours: i64| {
        let when = time::now() - TimeDelta::hours(hours);
        let working = support::session(&harbor, title, AgentStatus::Working);
        rested(working.with_timestamps(when, when))
    };
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(ago("Before the weekend", 70))),
        BusEvent::Session(Arc::new(ago("Weeks ago", 500))),
    ];
    support::feed(&shell, cx, events);
    let cut: Vec<String> = cockpit.read_with(cx, |cockpit, _| {
        let state = cockpit.state();
        assert_eq!(state.needs_you_count(), 1);
        state
            .cut_off()
            .map(|session| session.title.clone())
            .collect()
    });
    assert_eq!(cut, ["Before the weekend"]);
}

#[test]
fn only_a_turn_that_was_cut_is_marked() {
    let harbor = project("harbor_app");
    let at = |status| rested(support::session(&harbor, "Fix the total", status));
    for status in [
        AgentStatus::Idle,
        AgentStatus::ReadyForReview,
        AgentStatus::GateFailed,
    ] {
        let ended = at(status);
        assert_eq!(
            (ended.agent_status, ended.trouble),
            (AgentStatus::Done, None)
        );
    }
    let limited = rested(limited(&harbor, 90));
    assert_eq!(limited.agent_status, AgentStatus::Failed);
    assert_eq!(
        limited.trouble.map(|trouble| trouble.cause),
        Some(Cause::Limit(Limit::FiveHour)),
        "the reason it stopped is kept"
    );
}

#[gpui_kit::test]
fn a_session_nothing_was_said_in_offers_a_fresh_start(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut session = TaskSession::new("New session", "", "/work/harbor_app")
        .with_project(harbor.id)
        .with_agent_status(AgentStatus::Idle);
    session.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
    let session = rested(session);
    assert_eq!(
        (session.agent_status, &session.trouble),
        (AgentStatus::Done, &None)
    );
    listed(&shell, cx, harbor, &session);
    assert!(shows(ids::SESSION_ENDED, cx));
    assert!(shows(ids::SESSION_RESUME, cx));
}

#[gpui_kit::test]
fn a_limit_near_its_end_says_when_it_resets(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut session = support::session(&harbor, "Fix the total", AgentStatus::Idle);
    session.plan = Some(PlanUsage {
        five_hour_percent: Some(93),
        weekly_percent: Some(41),
        five_hour_resets_at: Some(time::now() + TimeDelta::minutes(90)),
        weekly_resets_at: None,
    });
    listed(&shell, cx, harbor, &session);
    let limit = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::BAR_PLAN).label().map(ToString::to_string))
    };
    let near = limit(cx).unwrap();
    assert!(
        near.starts_with("93% of the 5-hour limit, resets"),
        "{near}"
    );
    session.plan = Some(PlanUsage {
        five_hour_percent: Some(40),
        ..session.plan.unwrap()
    });
    session.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(session))]);
    let in_the_bar = cx.update(|window, _| window.try_find(ids::BAR_PLAN).is_some());
    assert!(
        !in_the_bar,
        "a limit that is far from its end is said by the strip alone"
    );
    let above = cx.update(|window, _| window.find(ids::STRIP_LIMITS).label().map(str::to_owned));
    assert!(above.unwrap_or_default().contains("40%"));
}

#[gpui_kit::test]
fn a_full_conversation_that_does_not_run_leads_on(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    for (cause, headline_is, main) in [
        (
            Cause::ContextFull,
            "This conversation got too long for Claude",
            "Resume",
        ),
        (
            Cause::Refused,
            "Claude did not accept this request",
            "Edit message",
        ),
    ] {
        let mut session = support::session(&harbor, "Fix the total", AgentStatus::NeedsYou);
        session.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
        session.trouble = Some(Trouble::new(cause).cutting_short(true));
        let session = rested(session);
        listed(&shell, cx, harbor.clone(), &session);
        assert_eq!(headline(cx), headline_is);
        assert_eq!(offers(cx), main, "{headline_is}");
        assert!(
            main == "Resume" || shows(ids::SESSION_NOTICE_ALSO, cx),
            "there is a way to run it again"
        );
    }
}

#[gpui_kit::test]
fn the_limit_of_one_model_counts_down_too(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let mut session = limited(&harbor, 90);
    if let Some(trouble) = &mut session.trouble {
        trouble.cause = Cause::Limit(Limit::Model("Opus".to_owned()));
    }
    listed(&shell, cx, harbor, &session);
    assert_eq!(headline(cx), "Your Opus limit is used up");
    let woken = Rc::new(Cell::new(0));
    let counted = woken.clone();
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    let _watching =
        cx.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    for _ in 0..180 {
        cx.executor().advance_clock(Duration::from_secs(1));
        frame(cx);
    }
    assert!((1..=4).contains(&woken.get()), "{} times", woken.get());
}

#[test]
fn a_session_cut_by_a_quit_rests_since_it_was_last_heard() {
    let harbor = project("harbor_app");
    let mut session = support::session(&harbor, "Fix the total", AgentStatus::Working);
    let last_heard = time::now() - TimeDelta::hours(3);
    session.updated_at = last_heard;
    assert_eq!(rested(session).rested_at, Some(last_heard));
}
