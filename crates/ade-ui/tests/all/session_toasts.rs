use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, DiffStat, TaskSession};
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px};

use crate::support::wakeups::live_for;
use crate::support::{cockpit, feed, frame, open, open_session, world};

const FOLDED: Duration = Duration::from_millis(500);

fn said(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .collect()
    })
}

fn now(session: &TaskSession, status: AgentStatus) -> TaskSession {
    let mut next = session.clone();
    next.agent_status = status;
    next.attention = (status == AgentStatus::NeedsYou).then(|| "Allow Bash: make".to_owned());
    next.touch();
    next
}

fn tell(shell: &Entity<Shell>, cx: &mut VisualTestContext, session: TaskSession) {
    feed(shell, cx, vec![BusEvent::Session(Arc::new(session))]);
}

#[gpui_kit::test]
fn a_toast_about_a_waiting_session_goes_when_it_no_longer_waits(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, ready, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);

    for status in [AgentStatus::NeedsYou, AgentStatus::GateFailed] {
        tell(&shell, cx, now(&running, status));
        assert_eq!(said(cx).len(), 1, "{status:?}");
        tell(&shell, cx, now(&running, AgentStatus::Working));
        assert!(said(cx).is_empty(), "{status:?}");
    }

    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));
    assert_eq!(said(cx).len(), 1);
    open_session(&shell, cx, running.id);
    assert!(said(cx).is_empty(), "the session it was about is open");

    open_session(&shell, cx, ready.id);
    tell(&shell, cx, now(&running, AgentStatus::Working));
    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));
    assert_eq!(said(cx).len(), 1);
    feed(&shell, cx, vec![BusEvent::ProjectRemoved(project.id)]);
    assert!(said(cx).is_empty(), "the session it was about is gone");
}

#[gpui_kit::test]
fn a_session_that_is_open_gets_no_toast_even_behind_another_app(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| cx.set_app_identity("dev.usta.test", "Usta"));
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    cx.deactivate_window();
    frame(cx);

    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));

    assert!(said(cx).is_empty());
    assert_eq!(cx.shown_system_notifications().len(), 1);
}

#[gpui_kit::test]
fn a_passing_note_is_not_cut_short_by_the_next_news_of_its_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);
    let done = now(&running, AgentStatus::ReadyForReview);
    tell(&shell, cx, done.clone());
    let mut counted = done;
    counted.diff = DiffStat {
        added: 3,
        removed: 1,
        files: 1,
    };
    counted.touch();
    tell(&shell, cx, counted);
    assert_eq!(said(cx), ["Ready for review"]);
    cx.executor().advance_clock(Duration::from_secs(7));
    frame(cx);
    assert_eq!(said(cx), ["Ready for review"], "longer than a passing note");
    cx.executor().advance_clock(Duration::from_secs(4));
    frame(cx);
    assert!(said(cx).is_empty());
}

#[gpui_kit::test]
fn a_question_left_unanswered_does_not_keep_its_toast(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);
    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));
    assert_eq!(said(cx).len(), 1);
    cx.executor().advance_clock(Duration::from_secs(11));
    frame(cx);
    assert!(said(cx).is_empty(), "the sidebar still says it");
}

#[gpui_kit::test]
fn a_toast_leaves_the_header_buttons_and_the_panel_tabs_free(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);
    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));
    assert!(cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.panel_shown()));
    live_for(FOLDED, cx);

    cx.update(|window, _| {
        let toast = window.find(ids::TOASTS).bounds();
        let tab = window.within(ids::PANEL_TABS).find(0usize).bounds();
        let buttons =
            [ids::SESSION_PIN, ids::SESSION_PANEL_TOGGLE].map(|id| window.find(id).bounds());
        for control in buttons.into_iter().chain([tab]) {
            assert!(control.bottom() <= toast.top());
        }
        let feed = window.find(ids::SESSION_HEAD).bounds();
        let panel = window.find(ids::PANEL_HEAD).bounds();
        assert!(toast.right() <= panel.left(), "never over the panel");
        let middle = feed.center().x - toast.center().x;
        assert!(middle.abs() <= px(1.), "in the middle of its column");
    });
}

#[gpui_kit::test]
fn what_a_pill_cannot_say_is_said_over_the_chat_and_home_says_it_itself(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);

    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));
    assert!(
        cx.update(|window, _| window.try_find(ids::pill_waits(running.id)).is_some()),
        "its pill has the amber dot"
    );
    assert_eq!(said(cx).len(), 1, "what it waits for is told in words");

    tell(&shell, cx, now(&running, AgentStatus::Working));
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);
    tell(&shell, cx, now(&running, AgentStatus::NeedsYou));
    assert!(said(cx).is_empty(), "on Home its island says it");
}
