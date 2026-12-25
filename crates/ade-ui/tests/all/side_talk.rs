use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, Whisper};
use ade_ui::cockpit::{Answered, Cockpit, SendBlock};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::agent::{permission, ready, settle, status, write, written};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::{agent_screen, feed, frame, open, use_fake_agent, wait_until};

const KEY: &str = "cmd-shift-l";
const PUT_AWAY: &str = "^U";

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    session: SessionId,
    cx: &'a mut VisualTestContext,
    _folder: tempfile::TempDir,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, session) = ready(&shell, folder.path(), cx);
    Desk {
        shell,
        cockpit,
        session,
        cx,
        _folder: folder,
    }
}

impl Desk<'_> {
    fn asks(&mut self, question: &str) {
        self.cx.update(|window, cx| {
            window.input(question, cx);
            window.press("enter", cx);
        });
        settle(self.cx);
    }

    fn screen(&mut self) -> String {
        agent_screen(&self.shell, self.session, self.cx)
    }

    fn reaches_the_agent(&mut self, words: &str) {
        let (shell, session) = (self.shell.clone(), self.session);
        let mut left = 200;
        wait_until(self.cx, words, |cx| {
            left -= 1;
            cx.executor().advance_clock(Duration::from_millis(40));
            assert!(left > 0, "{words}: {}", agent_screen(&shell, session, cx));
            agent_screen(&shell, session, cx).contains(words)
        });
    }

    fn says_beside(&mut self, text: &str) {
        let said = Whisper {
            agent: "a3b2".to_owned(),
            text: text.to_owned(),
        };
        let told = BusEvent::Whisper(self.session, Arc::new(said));
        feed(&self.shell, self.cx, vec![told]);
    }

    fn answers(&mut self) -> Vec<Answered> {
        let session = self.session;
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let asked = cockpit.asked_beside(session).iter();
            asked.map(|it| it.answered.clone()).collect()
        })
    }

    fn block(&mut self) -> Option<SendBlock> {
        let session = self.session;
        self.cockpit
            .read_with(self.cx, |cockpit, cx| cockpit.send_block_for(session, cx))
    }

    fn items(&mut self) -> usize {
        let session = self.session;
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(session);
            timeline.map_or(0, |timeline| timeline.items().len())
        })
    }
}

#[gpui_kit::test]
fn a_question_on_the_side_is_answered_in_the_sheet_and_nowhere_else(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    status(&desk.shell, desk.session, AgentStatus::Working, desk.cx);
    let before = desk.items();
    press(desk.cx, KEY);
    assert!(bounds(desk.cx, ids::SIDE_SHEET).is_some());
    desk.asks("which file\u{20}was it?");
    desk.reaches_the_agent("/btw which file was it?");
    desk.reaches_the_agent("^M");
    assert_eq!(desk.answers(), [Answered::NotYet]);
    assert_eq!(desk.block(), Some(SendBlock::NotHeard));

    write(desk.cx, "then add tests", "enter");
    assert!(!desk.screen().contains("then add tests"), "it waits");

    desk.says_beside("In **draft_queue.dart**.");
    assert_eq!(
        desk.answers(),
        [Answered::Said("In **draft_queue.dart**.".into())]
    );
    assert_eq!(desk.items(), before, "the talk knows nothing of it");
    desk.reaches_the_agent(PUT_AWAY);
    status(&desk.shell, desk.session, AgentStatus::Idle, desk.cx);
    desk.reaches_the_agent("then add tests");
    let screen = desk.screen();
    let at = |words: &str| screen.find(words).unwrap();
    assert!(at(PUT_AWAY) < at("then add tests"), "{screen}");
}

#[gpui_kit::test]
fn what_nobody_asked_for_is_not_shown_as_an_answer(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.says_beside("run the tests");
    assert_eq!(desk.answers(), []);
    press(desk.cx, KEY);
    desk.asks("what is left?");
    desk.reaches_the_agent("^M");
    desk.says_beside("Only the tests.");
    desk.says_beside("commit this");
    assert_eq!(desk.answers(), [Answered::Said("Only the tests.".into())]);
}

#[gpui_kit::test]
fn the_command_of_claude_code_opens_the_sheet_with_its_question(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    write(desk.cx, "/btw what is left?", "enter");
    assert!(bounds(desk.cx, ids::SIDE_SHEET).is_some());
    assert_eq!(written(&desk.shell, desk.cx), "");
    desk.reaches_the_agent("/btw what is left?");
    assert_eq!(desk.answers(), [Answered::NotYet]);
}

#[gpui_kit::test]
fn the_list_of_commands_leads_to_the_empty_sheet(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    write(desk.cx, "/bt", "enter");
    assert!(bounds(desk.cx, ids::SIDE_SHEET).is_some());
    assert_eq!(written(&desk.shell, desk.cx), "");
    desk.asks("what is left?");
    assert_eq!(desk.answers(), [Answered::NotYet], "the keyboard is there");
}

#[gpui_kit::test]
fn nothing_is_typed_into_an_open_question(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    press(desk.cx, KEY);
    status(&desk.shell, desk.session, AgentStatus::NeedsYou, desk.cx);
    permission(&desk.shell, desk.session, desk.cx);
    let before = desk.screen();
    desk.asks("may I ask?");
    desk.cx.executor().advance_clock(Duration::from_secs(2));
    settle(desk.cx);
    assert_eq!(desk.answers(), []);
    assert_eq!(desk.screen(), before);
}

#[gpui_kit::test]
fn an_answer_that_never_comes_is_said_and_the_line_is_free_again(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    press(desk.cx, KEY);
    desk.asks("are you there?");
    desk.reaches_the_agent("^M");
    desk.cx.executor().advance_clock(Duration::from_secs(61));
    settle(desk.cx);
    assert_eq!(desk.answers(), [Answered::Never]);
    assert!(bounds(desk.cx, ids::SIDE_TERMINAL).is_some());
    desk.reaches_the_agent(PUT_AWAY);
    desk.cx.executor().advance_clock(Duration::from_secs(1));
    settle(desk.cx);
    assert_eq!(desk.block(), None);
}

#[gpui_kit::test]
fn stop_reaches_the_agent_behind_the_open_answer(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    status(&desk.shell, desk.session, AgentStatus::Working, desk.cx);
    press(desk.cx, KEY);
    desk.asks("what is left?");
    desk.reaches_the_agent("^M");
    let session = desk.session;
    let stopped = desk
        .cockpit
        .update(desk.cx, |cockpit, cx| cockpit.interrupt(session, cx));
    assert!(stopped);
    assert!(!desk.screen().contains("^["), "first the answer goes away");
    desk.reaches_the_agent("^[");
    assert_eq!(desk.answers(), [Answered::Never]);
}

#[gpui_kit::test]
fn the_key_and_escape_close_it_and_the_message_box_has_the_keyboard(cx: &mut TestAppContext) {
    let desk = desk(cx);
    for close in [KEY, "escape"] {
        press(desk.cx, KEY);
        assert!(bounds(desk.cx, ids::SIDE_SHEET).is_some());
        press(desk.cx, close);
        frame(desk.cx);
        assert!(bounds(desk.cx, ids::SIDE_SHEET).is_none(), "{close}");
        desk.cx.update(|window, _| {
            let composer = window.find(ids::COMPOSER);
            assert!(composer.visible());
        });
        assert!(!has_focus(desk.cx, ids::SIDE_FIELD));
    }
}
