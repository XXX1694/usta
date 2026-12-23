#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_bridge::readiness::Account;
use ade_core::{AgentStatus, Cause};
use ade_ui::ids;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::failing::{Stage, headline, offers, presses, shows};
use support::frame;
use support::mac::{SIGNED_IN, SIGNED_OUT, until};

const EXPIRED: &str = "Your sign-in to Claude has expired";
const GONE: &str = "case \"$*\" in *--resume*) echo 'No conversation found with session ID: 5f0c2d0e' >&2\n\
    tell SessionEnd ',\"reason\":\"other\"'; exit 1 ;; esac\n\
    start; hear; prompt; answer \"Done.\"; hear; prompt; answer \"Done.\"; rest\n";
const ANSWERS: &str = "start; hear; prompt; answer \"Done.\"; rest\n";

fn failing(code: &str, words: &str) -> String {
    format!("start; hear; prompt; fail {code} \"{words}\"; hear; prompt; answer \"Done.\"; rest\n")
}

fn sees(id: &'static str, cx: &mut VisualTestContext) -> bool {
    shows(id, cx)
}

#[gpui_kit::test]
fn a_failed_start_in_a_new_folder_is_a_refusal_only_after_the_question(cx: &mut TestAppContext) {
    let stage = Stage::new("echo 'error: native binary not installed' >&2; exit 1\n");
    let (desk, cx) = stage.opens(cx);
    let config = stage.config(false);
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
    let id = desk.begins(stage.folder.path(), cx);
    assert_eq!(desk.is_in_trouble(id, cx).cause, Cause::NotStarted);
}

#[gpui_kit::test]
fn closing_the_sign_in_does_not_pretend_that_it_worked(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing(
        "authentication_failed",
        "Login expired · Please run /login",
    ));
    stage.mac.account("bin", SIGNED_IN);
    stage.mac.answers_steps_with("exec cat");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    until(cx, "the account to be looked at", |_| {
        stage.mac.asked().contains("auth status")
    });
    assert_eq!(headline(cx), EXPIRED);

    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the sign-in", |cx| sees(ids::STEP, cx));
    presses(ids::STEP_CANCEL, cx);
    until(cx, "the dialog to close", |cx| !sees(ids::STEP, cx));
    support::mac::passes(std::time::Duration::from_secs(8), cx);
    frame(cx);
    assert_eq!(headline(cx), EXPIRED);
    assert_eq!(offers(cx), "Sign in…");

    stage.mac.answers_steps_with("exit 0");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the sign-in to be believed", |cx| {
        headline(cx) == "You are signed in"
    });
}

#[gpui_kit::test]
fn a_sign_in_is_believed_by_a_claude_code_that_cannot_tell_the_account(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing(
        "authentication_failed",
        "Login expired · Please run /login",
    ));
    stage.mac.write("bin/version", "2.1.200 (Claude Code)\n");
    let (desk, cx) = stage.opens(cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    until(cx, "the account to stay unknown", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            matches!(cockpit.readiness().account, Account::Unknown(_))
        })
    });
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    assert_eq!(headline(cx), EXPIRED);

    stage.mac.answers_steps_with("exit 1");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the sign-in to fail", |cx| sees(ids::STEP, cx));
    support::mac::passes(std::time::Duration::from_secs(4), cx);
    presses(ids::STEP_CANCEL, cx);
    until(cx, "the dialog to close", |cx| !sees(ids::STEP, cx));
    support::mac::passes(std::time::Duration::from_secs(4), cx);
    frame(cx);
    assert_eq!(headline(cx), EXPIRED);

    stage.mac.answers_steps_with("exit 0");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the sign-in to be believed", |cx| {
        headline(cx) == "You are signed in"
    });
}

#[gpui_kit::test]
fn a_person_the_account_check_misses_can_write_all_the_same(cx: &mut TestAppContext) {
    let stage = Stage::new(ANSWERS);
    stage.mac.account("bin", SIGNED_OUT);
    let (desk, cx) = stage.opens(cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    until(cx, "the account to be known", |cx| {
        headline(cx) == "You are not signed in to Claude"
    });
    desk.says("fix the total", cx);
    assert!(shows(ids::queued(id, 0), cx));
    presses(ids::QUEUE_SEND, cx);
    until(cx, "the message to go", |_| stage.typed().len() == 1);
    until(cx, "the notice to go", |cx| {
        !shows(ids::SESSION_NOTICE, cx) && !desk.session(id, cx).prompt.is_empty()
    });
}

#[gpui_kit::test]
fn a_gateway_named_in_the_project_counts_as_an_account(cx: &mut TestAppContext) {
    let stage = Stage::new(ANSWERS);
    stage.mac.account("bin", SIGNED_OUT);
    let settings = stage.folder.path().join(".claude");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(
        settings.join("settings.json"),
        r#"{ "env": { "ANTHROPIC_BASE_URL": "https://ai.example.com", "ANTHROPIC_AUTH_TOKEN": "made-up" } }"#,
    )
    .unwrap();
    let (desk, cx) = stage.opens(cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    until(cx, "the account to be known", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.readiness().account.needs_sign_in())
    });
    until(cx, "the project to be read", |cx| headline(cx).is_empty());
    desk.says("fix the total", cx);
    until(cx, "the message to go", |_| stage.typed().len() == 1);
}

#[gpui_kit::test]
fn a_conversation_that_is_gone_can_be_begun_anew(cx: &mut TestAppContext) {
    let stage = Stage::new("start; hear; prompt; answer \"Done.\"; hear; exit 0\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the answer", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Idle && stage.typed().len() == 1
    });
    desk.says("bye", cx);
    until(cx, "the end", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Done
    });

    stage.plays(GONE);
    cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            assert!(cockpit.resume_session(id, window, cx));
        });
    });
    until(cx, "the reason", |cx| {
        headline(cx) == "Claude Code no longer has this conversation"
    });
    assert_eq!(offers(cx), "Start again");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "a new conversation", |cx| {
        stage.runs().len() == 3 && desk.trouble(id, cx).is_none()
    });
    let runs = stage.runs();
    assert!(runs[1].contains("--resume") && !runs[2].contains("--resume"));
    desk.is_ready(id, cx);
    desk.says("then add tests", cx);
    until(cx, "the message to go", |_| stage.typed().len() == 3);
}

#[gpui_kit::test]
fn a_new_conversation_does_not_begin_with_continue(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing(
        "authentication_failed",
        "Login expired · Please run /login",
    ));
    stage.mac.account("bin", SIGNED_OUT);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    until(cx, "the account to be looked at", |_| {
        stage.mac.asked().contains("auth status")
    });
    desk.says("then add tests", cx);
    stage.plays(GONE);
    stage.mac.account("bin", SIGNED_IN);
    until(cx, "the sign-in to be noticed", |cx| {
        headline(cx) == "You are signed in"
    });
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the reason", |cx| {
        headline(cx) == "Claude Code no longer has this conversation"
    });
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "the queue to go", |cx| {
        stage.typed().len() == 2 && desk.session(id, cx).agent_status == AgentStatus::Idle
    });
    support::mac::passes(std::time::Duration::from_secs(8), cx);
    assert_eq!(stage.typed(), ["fix the total", "then add tests"]);
}

#[gpui_kit::test]
fn what_a_button_runs_is_shown_before_it_is_pressed(cx: &mut TestAppContext) {
    let stage = Stage::new(&failing(
        "authentication_failed",
        "Not logged in · Please run /login",
    ));
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    desk.is_in_trouble(id, cx);
    frame(cx);
    assert_eq!(offers(cx), "Sign in…");
    let told = cx.update(|window, _| {
        use gpui_kit::test::TestWindowExt;
        window
            .try_find("session-notice-command")
            .and_then(|command| command.label().map(str::to_owned))
    });
    assert_eq!(told.as_deref(), Some("claude auth login"));
}
