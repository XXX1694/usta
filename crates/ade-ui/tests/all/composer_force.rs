use std::path::Path;

use ade_core::{AgentStatus, SessionId};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::agent::{
    SENDS_NOW, at_once, permission, ready, settle, speaks, status, write, written,
};
use crate::support::{agent_screen, open, use_fake_agent, wait_until};

const THE_KEY: &str = "^X^S";
const ESC: &str = "^[";
const BEFORE_THE_KEY: &str = "2.1.274 (Claude Code)";

fn working<'a>(
    version: &str,
    folder: &Path,
    cx: &'a mut TestAppContext,
) -> (
    Entity<Shell>,
    Entity<Cockpit>,
    SessionId,
    &'a mut VisualTestContext,
) {
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder, cx);
    let (cockpit, id) = ready(&shell, folder, cx);
    speaks(&cockpit, version, cx);
    status(&shell, id, AgentStatus::Working, cx);
    (shell, cockpit, id, cx)
}

fn shows(id: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

fn hears(shell: &Entity<Shell>, id: SessionId, words: &str, cx: &mut VisualTestContext) {
    wait_until(cx, words, |cx| {
        settle(cx);
        agent_screen(shell, id, cx).contains(words)
    });
}

#[gpui_kit::test]
fn a_forced_message_enters_the_turn_and_the_queue_stays(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cockpit, id, cx) = working(SENDS_NOW, folder.path(), cx);
    write(cx, "then add tests", "enter");
    write(cx, "use cents", "");
    settle(cx);
    assert!(
        shows(ids::COMPOSER_AT_ONCE, cx),
        "both ways stand in the box"
    );
    cx.update(|window, cx| window.click(ids::COMPOSER_AT_ONCE, cx));
    settle(cx);

    hears(&shell, id, THE_KEY, cx);
    let told = agent_screen(&shell, id, cx);
    assert!(told.find("use cents") < told.find(THE_KEY), "{told}");
    assert!(!told.contains(ESC), "nothing is stopped by Usta: {told}");
    assert!(!told.contains("then add tests"), "{told}");
    assert_eq!(written(&shell, cx), "");
    let waiting = cockpit.read_with(cx, |cockpit, _| cockpit.queued_for(id));
    assert_eq!(waiting, 1, "the queue is where it was");

    status(&shell, id, AgentStatus::Idle, cx);
    hears(&shell, id, "then add tests", cx);
    let told = agent_screen(&shell, id, cx);
    assert_eq!(told.matches(THE_KEY).count(), 1, "{told}");
}

#[gpui_kit::test]
fn an_older_claude_is_stopped_and_hears_the_forced_message_first(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, _, id, cx) = working(BEFORE_THE_KEY, folder.path(), cx);
    write(cx, "then add tests", "enter");
    let key = at_once(cx);
    write(cx, "use cents", key);
    hears(&shell, id, ESC, cx);
    assert!(!agent_screen(&shell, id, cx).contains("use cents"));

    status(&shell, id, AgentStatus::Idle, cx);
    hears(&shell, id, "use cents", cx);
    let told = agent_screen(&shell, id, cx);
    assert!(!told.contains("then add tests"), "one at a time: {told}");
    assert!(!told.contains(THE_KEY), "{told}");
    status(&shell, id, AgentStatus::Working, cx);
    status(&shell, id, AgentStatus::Idle, cx);
    hears(&shell, id, "then add tests", cx);
}

#[gpui_kit::test]
fn the_first_that_waits_can_be_sent_into_the_turn(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, _, id, cx) = working(SENDS_NOW, folder.path(), cx);
    write(cx, "then add tests", "enter");
    write(cx, "then push", "enter");
    cx.update(|window, cx| window.click(ids::QUEUE_AT_ONCE, cx));
    hears(&shell, id, THE_KEY, cx);
    let told = agent_screen(&shell, id, cx);
    assert!(told.contains("then add tests"), "{told}");
    assert!(!told.contains("then push"), "{told}");
    cx.update(|window, _| {
        assert!(window.try_find(ids::queued(id, 0)).is_none());
        assert!(window.try_find(ids::queued(id, 1)).is_some());
    });
}

#[gpui_kit::test]
fn a_card_still_holds_what_is_forced(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, _, id, cx) = working(SENDS_NOW, folder.path(), cx);
    write(cx, "then add tests", "enter");
    permission(&shell, id, cx);
    settle(cx);
    assert!(!shows(ids::COMPOSER_AT_ONCE, cx));
    assert!(!shows(ids::QUEUE_AT_ONCE, cx));
    let key = at_once(cx);
    write(cx, "use cents", key);
    settle(cx);
    let told = agent_screen(&shell, id, cx);
    assert!(
        !told.contains("use cents") && !told.contains(THE_KEY),
        "{told}"
    );
}

#[gpui_kit::test]
fn a_command_and_a_resting_agent_get_a_plain_enter(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, _, id, cx) = working(SENDS_NOW, folder.path(), cx);
    let key = at_once(cx);
    write(cx, "/model opus", "");
    settle(cx);
    assert!(!shows(ids::COMPOSER_AT_ONCE, cx));
    write(cx, "", "escape");
    write(cx, "", key);
    hears(&shell, id, "/model opus", cx);

    status(&shell, id, AgentStatus::Idle, cx);
    write(cx, "use cents", key);
    hears(&shell, id, "use cents^M", cx);
    assert!(!agent_screen(&shell, id, cx).contains(THE_KEY));
}
