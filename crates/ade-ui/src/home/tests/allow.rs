use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, PermissionDecision, SessionId, TaskSession, TraceKind,
    TracePayload, UserReply,
};
use gpui_kit::{KeyDownEvent, Keystroke, TestAppContext};

use super::{Desk, RESTED, asks, chosen, desk, told, two_who_wait};
use crate::ids;

fn asks_to_run(session: &TaskSession, command: &str) -> BusEvent {
    let payload = TracePayload::Permission {
        request_id: "r3".to_owned(),
        tool: "Bash".to_owned(),
        detail: command.to_owned(),
        asked: Some(Asked::new(AskedKind::Command, command)),
        decision: None,
        settled: None,
    };
    asks(session, TraceKind::Permission, payload)
}

fn decided(reply: Option<UserReply>) -> Option<(SessionId, PermissionDecision)> {
    match reply? {
        UserReply::Permission {
            session_id,
            decision,
            ..
        } => Some((session_id, decision)),
        _ => None,
    }
}

impl Desk<'_> {
    fn holds(&mut self, key: &'static str) {
        let keystroke = Keystroke::parse(key).unwrap();
        self.cx.simulate_event(KeyDownEvent {
            keystroke,
            is_held: true,
            prefer_character_input: false,
        });
        self.pass(1);
    }

    fn waits_to_run(&mut self, title: &str, command: &str) -> TaskSession {
        let session = self.session(title, AgentStatus::NeedsYou);
        self.hears(vec![told(&session), asks_to_run(&session, command)]);
        self.pass(RESTED);
        session
    }

    fn goes_on(&mut self, session: &TaskSession) {
        let mut works = session.clone();
        works.agent_status = AgentStatus::Working;
        self.hears(vec![told(&works)]);
        self.pass(RESTED);
    }
}

#[gpui_kit::test]
fn a_number_answers_a_question_that_has_stood_and_only_once(cx: &mut TestAppContext) {
    let (mut desk, port, _) = two_who_wait(cx);
    desk.press("2");
    assert_eq!(desk.told(), None, "it came just now");
    desk.pass(RESTED);
    desk.holds("2");
    assert_eq!(desk.told(), None, "the key is held from before");
    desk.press("9");
    assert_eq!(desk.told(), None, "there are two");
    desk.press("2");
    assert_eq!(chosen(desk.told()), Some((port.id, 1)));
    desk.press("1");
    assert_eq!(desk.told(), None, "an answer is given once");
    desk.goes_on(&port);
    desk.press("1");
    assert_eq!(desk.told(), None, "the next one has no numbers");
}

#[gpui_kit::test]
fn a_command_is_allowed_by_a_press_that_was_meant_and_by_no_number(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let install = desk.session("Install it", AgentStatus::NeedsYou);
    desk.hears(vec![
        told(&install),
        asks_to_run(&install, "npm install left-pad"),
    ]);
    let allow = ids::home_grant(install.id, "allow");
    desk.click(allow.clone());
    assert_eq!(desk.told(), None, "it came under the pointer just now");
    desk.pass(RESTED);
    for key in ["1", "y"] {
        desk.press(key);
        assert_eq!(desk.told(), None, "{key}");
    }
    assert!(!desk.sees(ids::home_answer(install.id)));
    desk.click(allow);
    let answer = Some((install.id, PermissionDecision::AllowOnce));
    assert_eq!(decided(desk.told()), answer);
    desk.goes_on(&install);

    let other = desk.waits_to_run("Test it", "npm test");
    desk.click(ids::home_grant(other.id, "deny"));
    let answer = Some((other.id, PermissionDecision::Deny));
    assert_eq!(decided(desk.told()), answer);
}

#[gpui_kit::test]
fn what_is_not_seen_whole_or_cannot_be_undone_is_answered_in_the_chat(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let lines = |count: usize| vec!["npm test"; count].join("\n");
    for (command, is_granted) in [
        (lines(8), true),
        (lines(9), false),
        ("rm -rf build".to_owned(), false),
    ] {
        let session = desk.waits_to_run("Run it", &command);
        let allow = desk.sees(ids::home_grant(session.id, "allow"));
        assert_eq!(allow, is_granted, "{command}");
        let answer = desk.sees(ids::home_answer(session.id));
        assert_eq!(answer, !is_granted, "{command}");
        desk.goes_on(&session);
    }
}

#[gpui_kit::test]
fn a_name_of_several_lines_does_not_stop_the_window(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let session = desk.session("Fix the total\nand the tax", AgentStatus::Working);
    desk.hears(vec![told(&session)]);
    assert!(desk.sees(ids::home_card(session.id)));
}
