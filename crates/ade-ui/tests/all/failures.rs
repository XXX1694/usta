use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ade_core::{AgentStatus, Cause, EventId, Limit, TimelineItem};
use ade_ui::cockpit::Wait;
use ade_ui::ids;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::agent::written;
use crate::support::failing::{Stage, headline, offers, presses, probe, shows};
use crate::support::mac::{SIGNED_IN, SIGNED_OUT, until};
use crate::support::{self, frame, later, open_session, wait_until};

const LIMITED: &str = r#"
start; hear; prompt; limits 3; sleep 0.2
fail rate_limit "You've hit your session limit · resets 3:45pm"
hear; prompt; answer "Done."; hear; prompt; answer "Done too."; rest
"#;

fn failing(code: &str, words: &str) -> String {
    format!("start; hear; prompt; fail {code} \"{words}\"; hear; prompt; answer \"Done.\"; rest\n")
}

#[gpui_kit::test]
fn a_limit_counts_down_and_continue_lights_up_when_it_is_over(cx: &mut TestAppContext) {
    let stage = Stage::new(LIMITED);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);

    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::Limit(Limit::FiveHour));
    assert!(trouble.resets_at.is_some());
    let need_you = |cx: &mut VisualTestContext| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.state().needs_you_count())
    };
    assert_eq!(need_you(cx), 0, "nobody can help it before the reset");
    crate::support::kept::call_the_projects(&desk.shell, cx);
    until(cx, "the list to say it quietly", |cx| {
        shows(ids::sidebar_waiting(id), cx)
    });
    crate::support::kept::send_the_projects_away(&desk.shell, cx);
    assert_eq!(headline(cx), "Your 5-hour limit is used up");
    assert_eq!(offers(cx), "Continue");
    desk.says("then add tests", cx);
    desk.cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(cockpit.waits_for(id, cx), Some(Wait::Reset));
    });
    assert!(shows(ids::queued(id, 0), cx));
    assert_eq!(
        stage.typed(),
        ["fix the total"],
        "nothing goes while the limit lasts"
    );

    until(cx, "the limit to be over", |cx| {
        headline(cx) == "Your limit has reset"
    });
    until(cx, "the person to be asked", |cx| need_you(cx) == 1);
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the agent to go on", |cx| {
        desk.trouble(id, cx).is_none()
    });
    until(cx, "the queue to follow", |_| stage.typed().len() == 3);
    assert_eq!(
        stage.typed(),
        ["fix the total", "^[continue", "then add tests"],
        "Escape first closes the menu Claude Code may show at a limit"
    );
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn each_cause_has_its_own_words_and_one_button(cx: &mut TestAppContext) {
    let stage = Stage::new("start; rest\n");
    let (desk, cx) = stage.opens(cx);
    for (code, words, said, button) in [
        (
            "server_error",
            "API Error: Repeated 529 Overloaded errors.",
            "Claude is overloaded right now",
            "Continue",
        ),
        (
            "unknown",
            "Unable to connect to API (ConnectionRefused)",
            "No connection to Claude",
            "Continue",
        ),
        (
            "model_not_found",
            "Model not found",
            "Opus is not available to you",
            "Choose another model",
        ),
        (
            "invalid_request",
            "Prompt is too long",
            "This conversation got too long for Claude",
            "Compact",
        ),
        (
            "billing_error",
            "Credit balance is too low",
            "Claude could not charge your account",
            "Open billing",
        ),
        (
            "invalid_request",
            "Image was too large",
            "Claude did not accept this request",
            "Edit message",
        ),
        (
            "unknown",
            "Something new",
            "The agent stopped, and Usta does not know why",
            "Continue",
        ),
    ] {
        stage.plays(&failing(code, words));
        let id = desk.begins(stage.folder.path(), cx);
        desk.is_ready(id, cx);
        desk.says("fix the total", cx);
        let trouble = desk.is_in_trouble(id, cx);
        assert_eq!(headline(cx), said);
        assert_eq!(offers(cx), button, "{said}");
        assert_eq!(trouble.code.as_deref(), Some(code));
        assert!(!shows(ids::SESSION_NOTICE_RAW, cx), "the code is folded");
        presses(ids::SESSION_NOTICE_DETAILS, cx);
        assert!(shows(ids::SESSION_NOTICE_RAW, cx));
        assert!(shows(ids::SESSION_NOTICE_COPY, cx));
    }
}

#[gpui_kit::test]
fn a_connection_that_comes_back_is_noticed(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing("unknown", "Unable to connect to API (ENOTFOUND)"));
    let (desk, cx) = stage.opens(cx);
    let online = Arc::new(AtomicBool::new(false));
    desk.cockpit.update(cx, |cockpit, _| {
        cockpit.feel_the_connection(probe(online.clone()));
    });
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    cx.executor().advance_clock(Duration::from_secs(11));
    frame(cx);
    assert_eq!(headline(cx), "No connection to Claude");

    online.store(true, Ordering::SeqCst);
    until(cx, "the connection to be noticed", |cx| {
        headline(cx) == "The connection is back"
    });
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the agent to go on", |cx| {
        desk.trouble(id, cx).is_none()
    });
    assert_eq!(stage.typed(), ["fix the total", "continue"]);
}

#[gpui_kit::test]
fn an_expired_sign_in_goes_on_in_a_new_run_after_signing_in(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing(
        "authentication_failed",
        "Login expired · Please run /login",
    ));
    stage.mac.account("bin", SIGNED_OUT);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::SignInExpired);
    assert_eq!(headline(cx), "Your sign-in to Claude has expired");
    until(cx, "the account to be looked at", |_| {
        stage.mac.asked().contains("auth status")
    });
    desk.says("then add tests", cx);
    assert!(shows(ids::queued(id, 0), cx));

    stage.plays("start; hear; prompt; answer \"Done.\"; hear; prompt; answer \"Done.\"; rest\n");
    stage.mac.account("bin", SIGNED_IN);
    until(cx, "the sign-in to be noticed", |cx| {
        headline(cx) == "You are signed in"
    });
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "both messages to go", |_| stage.typed().len() == 3);
    assert_eq!(
        stage.typed(),
        ["fix the total", "continue", "then add tests"]
    );
    let runs = stage.runs();
    assert_eq!(runs.len(), 2);
    assert!(runs[1].contains("--resume"), "{runs:?}");
    until(cx, "the trouble to go", |cx| desk.trouble(id, cx).is_none());
}

#[gpui_kit::test]
fn a_message_claude_code_did_not_take_is_kept_and_sent_again(cx: &mut TestAppContext) {
    let stage = Stage::new("start; hear; hear; prompt; answer \"Done.\"; rest\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    wait_until(cx, "the message to be swallowed", |_| {
        stage.typed().len() == 1
    });
    assert!(!shows(ids::SESSION_NOTICE, cx));

    cx.executor().advance_clock(Duration::from_secs(7));
    frame(cx);
    assert_eq!(headline(cx), "Claude Code did not take your message");
    desk.says("then add tests", cx);
    assert_eq!(stage.typed().len(), 1, "nothing more goes into that dialog");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    presses(ids::SESSION_NOTICE_ALSO, cx);
    until(cx, "the answer", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Idle && stage.typed().len() == 2
    });
    assert_eq!(stage.typed(), ["fix the total", "fix the total"]);
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn a_question_only_the_terminal_shows_leads_there(cx: &mut TestAppContext) {
    let stage = Stage::new(
        r#"start; hear; prompt
tell PreToolUse ',"tool_name":"Bash","tool_input":{"command":"ls"},"tool_use_id":"toolu_1"'
tell Notification ',"message":"Claude needs your permission to use Bash","notification_type":"permission_prompt"'
hear; tell PostToolUse ',"tool_name":"Bash","tool_input":{"command":"ls"},"tool_use_id":"toolu_1","tool_response":{"stdout":"src"}'; rest
"#,
    );
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    wait_until(cx, "the question", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::NeedsYou
    });
    frame(cx);
    assert_eq!(headline(cx), "Claude Code asks something in its terminal");
    assert_eq!(offers(cx), "Answer in terminal");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    cx.update(|window, cx| {
        assert!(desk.cockpit.read(cx).types_in_a_terminal(window, cx));
        use gpui_kit::test::TestWindowExt;
        window.input("1", cx);
        window.press("enter", cx);
    });
    until(cx, "the work to go on", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Working
    });
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn several_agents_at_the_limit_each_say_so_and_go_on_alone(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing("rate_limit", "You've hit your session limit"));
    let (desk, cx) = stage.opens(cx);
    let ids_of: Vec<_> = (0..3)
        .map(|_| {
            let id = desk.begins(stage.folder.path(), cx);
            desk.is_ready(id, cx);
            desk.says("fix the total", cx);
            desk.is_in_trouble(id, cx);
            id
        })
        .collect();
    open_session(&desk.shell, cx, ids_of[1]);
    assert_eq!(headline(cx), "Your 5-hour limit is used up");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the second to go on", |cx| {
        desk.trouble(ids_of[1], cx).is_none()
    });
    for id in [ids_of[0], ids_of[2]] {
        assert!(desk.trouble(id, cx).is_some());
        crate::support::kept::call_the_projects(&desk.shell, cx);
        assert!(shows(ids::sidebar_waiting(id), cx));
    }
}

#[gpui_kit::test]
fn a_draft_stays_in_the_box_when_the_agent_fails(cx: &mut TestAppContext) {
    let stage = Stage::new(
        "start; hear; prompt; sleep 1; fail server_error \"API Error: 500 Internal server error\"; rest\n",
    );
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    support::agent::write(cx, "half a thought", "");
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::ServerFault);
    later(cx);
    assert_eq!(written(&desk.shell, cx), "half a thought");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    assert_eq!(written(&desk.shell, cx), "half a thought");
}

#[gpui_kit::test]
fn the_notice_is_answered_without_a_mouse(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing("unknown", "Something new"));
    let (desk, cx) = stage.opens(cx);
    support::keys::bind(&desk.shell, cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    support::keys::press(cx, "shift-tab");
    support::keys::press(cx, "enter");
    assert!(
        shows(ids::SESSION_NOTICE_RAW, cx),
        "Details is the last answer"
    );
    for _ in 0..2 {
        support::keys::press(cx, "shift-tab");
    }
    support::keys::press(cx, "enter");
    until(cx, "the agent to go on", |cx| {
        desk.trouble(id, cx).is_none()
    });
    assert_eq!(stage.typed(), ["fix the total", "continue"]);
}

#[gpui_kit::test]
fn a_press_on_continue_is_an_event_and_the_same_word_typed_is_a_message(cx: &mut TestAppContext) {
    let scene = failing("unknown", "Something new");
    let stage = Stage::new(&scene.replace("rest\n", "hear; prompt; answer \"Done.\"; rest\n"));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    let asked = |cx: &mut VisualTestContext| -> Vec<EventId> {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap().items().iter();
            let asked = told.filter(|item| matches!(item, TimelineItem::Prompt(_)));
            asked.map(TimelineItem::key).collect()
        })
    };
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the press to be heard", |cx| asked(cx).len() == 2);
    until(cx, "the agent to rest", |cx| {
        let status = desk.session(id, cx).agent_status;
        matches!(status, AgentStatus::Idle | AgentStatus::ReadyForReview)
    });
    desk.says("continue", cx);
    until(cx, "the word to be heard", |cx| asked(cx).len() == 3);
    let asked = asked(cx);
    until(cx, "the word of the person to stand in the chat", |cx| {
        shows(ids::prompt(asked[2]), cx)
    });
    assert!(shows(ids::timeline_row(asked[1]), cx), "the button");
    assert!(!shows(ids::prompt(asked[1]), cx));
    assert!(!shows(ids::timeline_row(asked[2]), cx));
    assert_eq!(stage.typed(), ["fix the total", "continue", "continue"]);
}
