use std::time::Duration;

use ade_core::{AgentStatus, Effort, PermissionMode, SessionId};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, TestAppContext, VisualTestContext};

use crate::support::agent::{SENDS_NOW, at_once, speaks};
use crate::support::failing::{Desk, Stage, headline, offers, presses, shows};
use crate::support::mac::{passes, until};
use crate::support::{agent_screen, frame, later, wait_until};

pub const ASKS: &str = "Claude Code asks something in its terminal";
pub const CHOICE: &str = "printf ' Do you want to proceed?\\n > 1. Yes\\n   2. No\\n\\n Esc to cancel - Tab to amend\\n'";
const WRAPPED: &str = "printf ' > 1. Default\\n   2. Opus\\n\\n Enter to select - Up/Down to navigate - Esc to\\n cancel\\n'";
pub const WIPED: &str = "printf '\\033[2J\\033[Hready\\n'";
const BEGINS: &str = r#"tell PreToolUse ',"tool_name":"Bash","tool_input":{"command":"ls"},"tool_use_id":"toolu_1"'"#;
const NOTICE: &str = r#"tell Notification ',"message":"Claude needs your permission to use Bash","notification_type":"permission_prompt"'"#;
const ENDS: &str = r#"tell PostToolUse ',"tool_name":"Bash","tool_input":{"command":"ls"},"tool_use_id":"toolu_1","tool_response":{"stdout":"src"}'"#;

pub fn answers_in_the_terminal(desk: &Desk, text: &str, cx: &mut VisualTestContext) {
    presses(ids::SESSION_NOTICE_MAIN, cx);
    cx.update(|window, cx| {
        assert!(desk.cockpit.read(cx).types_in_a_terminal(window, cx));
        window.input(text, cx);
        window.press("enter", cx);
    });
}

fn tries_every_way_to_type(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) {
    desk.says("then add tests", cx);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("and the docs", cx);
        window.press("cmd-enter", cx);
    });
    later(cx);
    let view = desk.shell.read_with(cx, |shell, _| shell.session().clone());
    view.update(cx, |view, cx| {
        assert!(!view.run_command("/compact", cx));
        assert!(!view.run_command("/goal make the tests pass", cx));
        view.pick_effort(id, Effort::Low, cx);
        view.cycle_model(cx);
        view.cycle_mode(cx);
    });
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.switch_mode(id, PermissionMode::Plan, cx);
        assert!(!cockpit.send_prompt_to(id, "continue", cx));
    });
    later(cx);
    frame(cx);
    assert!(!shows(ids::QUEUE_SEND, cx), "no way around the question");
}

#[gpui_kit::test]
fn nothing_is_typed_into_a_question_only_the_terminal_shows(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; {BEGINS}; {CHOICE}; {NOTICE}\nhear; {WIPED}; {ENDS}\n\
         answer \"Done.\"; hear; prompt; answer \"Done.\"; hear; prompt; answer \"Done.\"; rest\n"
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    wait_until(cx, "the question", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::NeedsYou
    });
    frame(cx);
    let before = desk.session(id, cx);

    tries_every_way_to_type(&desk, id, cx);
    assert_eq!(stage.typed(), ["fix the total"]);
    let after = desk.session(id, cx);
    assert_eq!(after.permission_mode, before.permission_mode);
    assert_eq!((after.effort, after.model), (before.effort, before.model));
    assert_eq!(headline(cx), ASKS);
    assert!(shows(ids::queued(id, 0), cx) && shows(ids::queued(id, 1), cx));

    answers_in_the_terminal(&desk, "1", cx);
    until(cx, "the messages to go by themselves", |_| {
        stage.typed().len() == 4
    });
    assert_eq!(
        stage.typed(),
        ["fix the total", "1", "then add tests", "and the docs"],
        "no Escape and no Shift-Tab came before the answer"
    );
}

#[gpui_kit::test]
fn an_answered_question_is_over_before_the_approved_command_ends(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "stty -ixon eol '^S'; start; hear; prompt; {BEGINS}; {CHOICE}; {NOTICE}\n\
         hear; {WIPED}; hears_at_once; rest\n"
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    speaks(&desk.cockpit, SENDS_NOW, cx);
    desk.says("fix the total", cx);
    until(cx, "the question", |cx| headline(cx) == ASKS);
    passes(Duration::from_secs(10), cx);
    frame(cx);
    assert_eq!(headline(cx), ASKS, "nobody has answered yet");

    answers_in_the_terminal(&desk, "1", cx);
    until(cx, "the question to be over", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Working
    });
    assert!(!shows(ids::SESSION_NOTICE, cx));
    let key = at_once(cx);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("and the docs", cx);
        window.press(key, cx);
    });
    until(cx, "the message to go at once", |_| {
        stage.typed().len() == 3
    });
    assert_eq!(stage.typed(), ["fix the total", "1", "and the docs^X^S"]);
}

#[gpui_kit::test]
fn a_question_the_screen_never_showed_is_not_called_answered(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; {BEGINS}; {NOTICE}\nhear; {ENDS}; rest\n"
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the question", |cx| headline(cx) == ASKS);
    passes(Duration::from_secs(10), cx);
    frame(cx);
    assert_eq!(headline(cx), ASKS);
    answers_in_the_terminal(&desk, "1", cx);
    until(cx, "the work to go on", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Working
    });
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn a_choice_with_a_wrapped_foot_is_seen(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; answer \"Done.\"; {WRAPPED}\nhear; rest\n"
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the choice", |cx| {
        agent_screen(&desk.shell, id, cx).contains("cancel")
            && desk.session(id, cx).agent_status == AgentStatus::Idle
    });
    tries_every_way_to_type(&desk, id, cx);
    assert_eq!(stage.typed(), ["fix the total"]);
    assert_eq!(headline(cx), ASKS);
}

const RULE: &str = "────────────────────────────────";

fn unknown_choice() -> String {
    format!("printf '{RULE}\\n Weiter?\\n ❯ 1. Ja\\n   2. Nein\\n\\n Umschalt zum Umkehren\\n'")
}

fn a_prompt(above: &str) -> String {
    format!("printf '\\033[2J\\033[H{above}\\n{RULE}\\n❯ \\n{RULE}\\n  Opus 5.6\\n'")
}

#[gpui_kit::test]
fn a_question_in_words_nobody_knows_calls_the_person(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; answer \"Done.\"; {}\nhear; {}; hear; prompt; answer \"Done.\"; rest\n",
        unknown_choice(),
        a_prompt("Gut.")
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the choice", |cx| {
        agent_screen(&desk.shell, id, cx).contains("Weiter?")
    });
    cx.update(|window, cx| {
        window.activate_window();
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.show_agent_terminal(window, cx));
    });
    frame(cx);
    let sees = |cockpit: &Cockpit, cx: &App| cockpit.sees_the_agent(id, cx);
    assert!(desk.cockpit.read_with(cx, sees));
    passes(Duration::from_secs(8), cx);
    assert_eq!(
        desk.session(id, cx).agent_status,
        AgentStatus::Idle,
        "the person has it before them"
    );
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    until(cx, "the person to be called", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::NeedsYou
    });
    assert_eq!(headline(cx), ASKS);
    tries_every_way_to_type(&desk, id, cx);
    assert_eq!(stage.typed(), ["fix the total"]);

    answers_in_the_terminal(&desk, "1", cx);
    until(cx, "the question to be over", |cx| {
        desk.session(id, cx).agent_status != AgentStatus::NeedsYou
    });
    until(cx, "the first message to go by itself", |_| {
        stage.typed().len() >= 3
    });
    assert_eq!(stage.typed()[..3], ["fix the total", "1", "then add tests"]);
}

#[gpui_kit::test]
fn a_list_in_an_answer_above_the_prompt_calls_nobody(cx: &mut TestAppContext) {
    let list = "Do you want to proceed?\\n ❯ 1. Yes\\n   2. No\\n Esc to cancel";
    let stage = Stage::new(&format!(
        "start; hear; prompt; answer \"Done.\"; {}\nhear; prompt; answer \"Done.\"; rest\n",
        a_prompt(list)
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the answer", |cx| {
        agent_screen(&desk.shell, id, cx).contains("Do you want to proceed?")
    });
    passes(Duration::from_secs(15), cx);
    assert_eq!(desk.session(id, cx).agent_status, AgentStatus::Idle);
    assert!(!shows(ids::SESSION_NOTICE, cx));
    desk.says("then add tests", cx);
    until(cx, "the message to go", |_| stage.typed().len() == 2);
}

#[gpui_kit::test]
fn nothing_is_typed_where_the_prompt_was_and_is_no_more(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; answer \"Done.\"; {}\nhear; prompt; answer \"Done.\"; {WIPED}\n\
         hear; prompt; answer \"Done.\"; rest\n",
        a_prompt("Gut.")
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the prompt", |cx| {
        agent_screen(&desk.shell, id, cx).contains("Opus 5.6")
    });
    passes(Duration::from_secs(2), cx);
    desk.says("then add tests", cx);
    until(cx, "the prompt to be gone", |cx| {
        stage.typed().len() == 2 && !agent_screen(&desk.shell, id, cx).contains("Opus 5.6")
    });
    passes(Duration::from_secs(5), cx);
    assert_ne!(desk.session(id, cx).agent_status, AgentStatus::NeedsYou);
    desk.cockpit.update(cx, |cockpit, cx| {
        assert!(!cockpit.send_prompt_to(id, "continue", cx));
    });
    later(cx);
    assert_eq!(stage.typed().len(), 2, "nobody knows what stands there");
}

#[gpui_kit::test]
fn a_question_no_hook_tells_of_is_seen_before_anything_is_typed(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; answer \"Done.\"; {CHOICE}\nhear; {WIPED}\n\
         hear; prompt; answer \"Done.\"; hear; prompt; answer \"Done.\"; rest\n"
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the choice", |cx| {
        agent_screen(&desk.shell, id, cx).contains("Esc to cancel")
            && desk.session(id, cx).agent_status == AgentStatus::Idle
    });

    tries_every_way_to_type(&desk, id, cx);
    assert_eq!(stage.typed(), ["fix the total"]);
    assert_eq!(headline(cx), ASKS);
    assert_eq!(offers(cx), "Answer in terminal");
    assert!(shows(ids::queued(id, 0), cx));

    answers_in_the_terminal(&desk, "2", cx);
    until(cx, "the messages to go by themselves", |_| {
        stage.typed().len() == 4
    });
    assert_eq!(
        stage.typed(),
        ["fix the total", "2", "then add tests", "and the docs"]
    );
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn a_mode_is_not_typed_into_the_question_about_trust(cx: &mut TestAppContext) {
    let stage = Stage::new(
        "echo 'Trust this folder?'; hear; start; hear; prompt; answer \"Done.\"; rest\n",
    );
    let (desk, cx) = stage.opens(cx);
    let config = stage.config(false);
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
    let id = desk.begins(stage.folder.path(), cx);
    until(cx, "the question to be told", |cx| !headline(cx).is_empty());
    let before = desk.session(id, cx).permission_mode;
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.switch_mode(id, PermissionMode::Plan, cx);
    });
    later(cx);
    assert_eq!(desk.session(id, cx).permission_mode, before);
    answers_in_the_terminal(&desk, "yes", cx);
    until(cx, "the answer to arrive", |_| !stage.typed().is_empty());
    assert_eq!(stage.typed(), ["yes"]);
}

#[gpui_kit::test]
fn a_message_is_sent_again_only_after_a_look_at_the_terminal(cx: &mut TestAppContext) {
    let stage = Stage::new("start; hear; hear; prompt; answer \"Done.\"; rest\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    wait_until(cx, "the message to be swallowed", |_| {
        stage.typed().len() == 1
    });
    cx.executor().advance_clock(Duration::from_secs(7));
    frame(cx);
    assert_eq!(headline(cx), "Claude Code did not take your message");
    assert!(
        !shows(ids::SESSION_NOTICE_ALSO, cx),
        "it may lie in a question nobody has seen"
    );
    tries_every_way_to_type(&desk, id, cx);
    let again = desk
        .cockpit
        .update(cx, |cockpit, cx| cockpit.send_again(id, cx));
    assert!(!again);
    assert_eq!(stage.typed(), ["fix the total"]);

    assert_eq!(offers(cx), "Show terminal");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    presses(ids::SESSION_NOTICE_ALSO, cx);
    until(cx, "the message to arrive", |_| stage.typed().len() >= 2);
    assert_eq!(stage.typed()[1], "fix the total");
}

#[gpui_kit::test]
fn a_model_that_was_not_told_is_not_called_chosen(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!(
        "start; hear; prompt; fail model_not_found \"Model not found\"; {CHOICE}; hear; rest\n"
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    until(cx, "the choice", |cx| {
        agent_screen(&desk.shell, id, cx).contains("Esc to cancel")
    });
    let known = desk.session(id, cx).model;
    let view = desk.shell.read_with(cx, |shell, _| shell.session().clone());
    view.update(cx, |view, cx| view.cycle_model(cx));
    later(cx);
    let session = desk.session(id, cx);
    assert_eq!(session.model, known);
    assert!(!session.trouble.unwrap().is_over);
    assert_eq!(stage.typed(), ["fix the total"]);
}

#[gpui_kit::test]
fn a_continue_nobody_took_leads_to_the_terminal(cx: &mut TestAppContext) {
    let stage = Stage::new(
        "start; hear; prompt; fail server_error \"API Error: 500 Internal server error\"\n\
         hear; hear; prompt; answer \"Done.\"; rest\n",
    );
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    assert_eq!(offers(cx), "Continue");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    wait_until(cx, "the word to be swallowed", |_| stage.typed().len() == 2);
    cx.executor().advance_clock(Duration::from_secs(7));
    frame(cx);
    assert_eq!(headline(cx), "Claude Code did not take your message");
    assert_eq!(offers(cx), "Show terminal");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    presses(ids::SESSION_NOTICE_ALSO, cx);
    until(cx, "the agent to go on", |cx| {
        desk.trouble(id, cx).is_none()
    });
    assert_eq!(stage.typed(), ["fix the total", "continue", "continue"]);
}
