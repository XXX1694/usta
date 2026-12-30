use ade_core::{SessionId, TaskSession, time};
use chrono::TimeDelta;
use serde_json::json;
use tokio::sync::oneshot;

use super::*;
use crate::event::HookEvent;
use crate::status::StatusLine;

fn line(session: SessionId) -> Incoming {
    Incoming::Status {
        session,
        status: Box::new(StatusLine::default()),
        line: oneshot::channel().0,
    }
}

fn hook(session: SessionId, name: &str) -> Incoming {
    let event = HookEvent::parse(json!({ "hook_event_name": name })).unwrap();
    Incoming::Event {
        session,
        event,
        passed: None,
    }
}

fn is_heard_by(live: &mut Live, message: &Incoming, now: Instant) -> bool {
    let long_ago = time::now() - TimeDelta::minutes(5);
    live.session.heard_at = Some(long_ago);
    live.stirs(message, now);
    live.session.heard_at > Some(long_ago)
}

#[test]
fn a_status_line_carries_a_long_thought_after_the_hooks_but_not_for_ever() {
    let mut live = Live::new(TaskSession::new("Cart", "", "/work/shop"));
    let (id, now) = (live.session.id, Instant::now());
    let line = line(id);
    assert!(!is_heard_by(&mut live, &line, now), "no hook spoke yet");

    assert!(is_heard_by(&mut live, &hook(id, "SessionStart"), now));
    let almost = now + HOOKS_MAY_REST - Duration::from_secs(1);
    assert!(is_heard_by(&mut live, &line, almost), "it thinks");
    let late = now + HOOKS_MAY_REST;
    assert!(!is_heard_by(&mut live, &line, late), "nobody guards it");

    assert!(is_heard_by(&mut live, &hook(id, "UserPromptSubmit"), late));
    assert!(is_heard_by(&mut live, &line, late));
    assert!(!is_heard_by(&mut live, &hook(id, "SessionEnd"), late));
    assert!(!is_heard_by(&mut live, &line, late), "it has ended");
}

#[test]
fn a_session_heard_before_usta_came_back_is_not_given_up_at_once() {
    let mut session = TaskSession::new("Cart", "", "/work/shop");
    session.heard_at = Some(time::now());
    let mut live = Live::new(session);
    let line = line(live.session.id);
    assert!(is_heard_by(&mut live, &line, Instant::now()));
}
