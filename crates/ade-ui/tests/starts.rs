#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_bridge::Greeting;
use ade_core::{AgentKind, AgentStatus, Cause};
use ade_ui::cockpit::{Choices, Link, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::agent::write;
use support::failing::{CONVERSATION, Stage, headline, offers, presses, shows};
use support::mac::{SIGNED_IN, SIGNED_OUT, until};
use support::{agent_screen, frame, later, wait_until};

const ANSWERS: &str = "start; hear; prompt; answer \"Done.\"; rest\n";

#[gpui_kit::test]
fn a_question_about_trust_is_told_and_nothing_is_typed_into_it(cx: &mut TestAppContext) {
    let stage = Stage::new(&format!("echo 'Trust this folder?'; hear; {ANSWERS}"));
    let (desk, cx) = stage.opens(cx);
    let config = stage.config(false);
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
    let id = desk.begins(stage.folder.path(), cx);
    wait_until(cx, "the question", |cx| {
        agent_screen(&desk.shell, id, cx).contains("Trust this folder?")
    });
    assert!(shows(ids::SESSION_STARTING, cx));
    desk.says("fix the total", cx);

    until(cx, "the question to be told", |cx| {
        headline(cx) == "Claude Code asks if you trust this folder"
    });
    let link = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.agent_link(cockpit.state().session(id).unwrap())
    });
    assert_eq!(link, Link::Greets(Greeting::Trust));
    assert_eq!(stage.typed(), Vec::<String>::new());
    assert!(shows(ids::queued(id, 0), cx));

    assert_eq!(offers(cx), "Answer in terminal");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    cx.update(|window, cx| {
        assert!(desk.cockpit.read(cx).types_in_a_terminal(window, cx));
        window.input("yes", cx);
        window.press("enter", cx);
    });
    until(cx, "the message to go by itself", |_| {
        stage.typed().len() == 2
    });
    assert_eq!(stage.typed(), ["yes", "fix the total"]);
    assert!(!shows(ids::SESSION_NOTICE, cx));
    cx.update(|window, cx| {
        assert!(
            !desk.cockpit.read(cx).types_in_a_terminal(window, cx),
            "the keyboard is back at the message box"
        );
    });
}

#[gpui_kit::test]
fn a_folder_that_was_not_trusted_can_be_tried_again(cx: &mut TestAppContext) {
    let stage = Stage::new("echo 'Trust this folder?'; hear; exit 1\n");
    let (desk, cx) = stage.opens(cx);
    let config = stage.config(false);
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
    let id = desk.begins(stage.folder.path(), cx);
    until(cx, "the question to be told", |cx| !headline(cx).is_empty());
    presses(ids::SESSION_NOTICE_MAIN, cx);
    cx.update(|window, cx| window.press("enter", cx));
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::FolderRefused);
    assert_eq!(offers(cx), "Start again");
}

#[gpui_kit::test]
fn a_claude_code_never_set_up_is_told_apart(cx: &mut TestAppContext) {
    let stage = Stage::new("echo 'Choose a look'; hear; rest\n");
    let (desk, cx) = stage.opens(cx);
    let config = stage.settings("{}");
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
    desk.begins(stage.folder.path(), cx);
    until(cx, "the first settings to be told", |cx| {
        headline(cx) == "Claude Code has two short questions first"
    });
}

#[gpui_kit::test]
fn a_slow_start_counts_and_only_a_long_one_is_a_riddle(cx: &mut TestAppContext) {
    let stage = Stage::new("while [ ! -f \"$stage/go\" ]; do sleep 0.05; done\nstart; rest\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    wait_until(cx, "the program", |_| stage.runs().len() == 1);
    cx.executor().advance_clock(Duration::from_secs(9));
    frame(cx);
    let link = |cx: &mut gpui_kit::VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.agent_link(cockpit.state().session(id).unwrap())
        })
    };
    assert_eq!(link(cx), Link::Slow);
    assert!(shows(ids::SESSION_STARTING, cx) && !shows(ids::SESSION_NOTICE, cx));

    cx.executor().advance_clock(Duration::from_secs(60));
    frame(cx);
    assert_eq!(link(cx), Link::Silent);
    assert_eq!(headline(cx), "Claude Code has not answered yet");
    assert!(shows(ids::SESSION_NOTICE_ALSO, cx));

    stage.mac.write("bin/go", "");
    desk.is_ready(id, cx);
    frame(cx);
    assert!(!shows(ids::SESSION_NOTICE, cx) && !shows(ids::SESSION_STARTING, cx));
}

#[gpui_kit::test]
fn what_did_not_start_says_its_last_words_and_starts_again(cx: &mut TestAppContext) {
    let stage = Stage::new("echo 'claude: error: native binary not installed' >&2; exit 1\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::NotStarted);
    assert!(
        trouble
            .said
            .unwrap()
            .contains("native binary not installed")
    );
    assert_eq!(headline(cx), "Claude Code did not start");
    assert!(shows(ids::SESSION_NOTICE_RAW, cx), "the reason is in sight");

    desk.says("fix the total", cx);
    assert!(shows(ids::queued(id, 0), cx), "it can be written already");
    stage.plays(ANSWERS);
    assert_eq!(offers(cx), "Start again");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    desk.is_ready(id, cx);
    assert_eq!(desk.trouble(id, cx), None);
    until(cx, "the message to arrive", |_| stage.typed().len() == 1);
    assert!(!stage.runs()[1].contains("--resume"));
}

#[gpui_kit::test]
fn a_claude_code_that_is_gone_is_installed_from_the_chat(cx: &mut TestAppContext) {
    let stage = Stage::new("exit 127\n");
    stage.mac.write("bin/version", "");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::NotInstalled);
    assert_eq!(headline(cx), "Claude Code is not on this Mac");
    assert_eq!(offers(cx), "Install Claude Code…");
}

#[gpui_kit::test]
fn a_crash_keeps_the_conversation_and_goes_on_in_one_press(cx: &mut TestAppContext) {
    let stage =
        Stage::new("start; hear; prompt; sleep 0.3; echo 'panic: out of luck' >&2; exit 3\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::Crashed { code: 3 });
    assert!(trouble.cut_short);
    assert!(trouble.said.unwrap().contains("panic: out of luck"));
    assert_eq!(headline(cx), "Claude Code closed with an error");
    desk.says("then add tests", cx);
    assert!(shows(ids::queued(id, 0), cx), "it waits, and says so");

    stage.plays("start; hear; prompt; answer \"Done.\"; hear; prompt; answer \"Done.\"; rest\n");
    assert_eq!(offers(cx), "Continue");
    presses(ids::SESSION_NOTICE_MAIN, cx);
    until(cx, "both messages to go", |_| stage.typed().len() == 3);
    assert_eq!(
        stage.typed(),
        ["fix the total", "continue", "then add tests"]
    );
    assert!(stage.runs()[1].contains(&format!("--resume {CONVERSATION}")));
    assert_eq!(desk.trouble(id, cx), None);
}

#[gpui_kit::test]
fn a_killed_agent_is_not_called_a_crash(cx: &mut TestAppContext) {
    let stage = Stage::new("start; hear; kill -9 $$\n");
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::Killed { signal: Some(9) });
    assert_eq!(headline(cx), "Something stopped Claude Code");
    assert_eq!(desk.session(id, cx).agent_status, AgentStatus::Failed);
}

#[gpui_kit::test]
fn a_start_while_signed_out_goes_on_by_itself_after_the_sign_in(cx: &mut TestAppContext) {
    let stage = Stage::new(ANSWERS);
    stage.mac.account("bin", SIGNED_OUT);
    let (desk, cx) = stage.opens(cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the account to be known", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.readiness().account.needs_sign_in())
    });
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    assert_eq!(headline(cx), "You are not signed in to Claude");
    assert_eq!(offers(cx), "Sign in…");
    desk.says("fix the total", cx);
    assert!(shows(ids::queued(id, 0), cx));
    assert_eq!(stage.typed(), Vec::<String>::new());

    stage.mac.account("bin", SIGNED_IN);
    until(cx, "the message to go in a new run", |_| {
        stage.typed().len() == 1
    });
    assert_eq!(stage.runs().len(), 2);
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn a_folder_that_is_gone_is_named_in_the_chat(cx: &mut TestAppContext) {
    let stage = Stage::new(ANSWERS);
    let (desk, cx) = stage.opens(cx);
    let gone = stage.folder.path().join("moved away");
    let id = desk.begins(&gone, cx);
    let trouble = desk.is_in_trouble(id, cx);
    assert_eq!(trouble.cause, Cause::FolderMissing);
    assert_eq!(headline(cx), "The project folder is not there");
    std::fs::create_dir(&gone).unwrap();
    presses(ids::SESSION_NOTICE_MAIN, cx);
    desk.is_ready(id, cx);
    assert!(!shows(ids::SESSION_NOTICE, cx));
}

#[gpui_kit::test]
fn a_new_session_leaves_the_side_panel_as_the_person_had_it(cx: &mut TestAppContext) {
    let stage = Stage::new(ANSWERS);
    let (desk, cx) = stage.opens(cx);
    let panel = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            (!cockpit.panel_collapsed(), cockpit.panel_tab())
        })
    };
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    let open = panel(cx);
    assert_eq!(open, (true, PanelTab::Preview));
    let first = desk.begins(stage.folder.path(), cx);
    assert_eq!(panel(cx), open, "an open tab stays");

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    let hidden = panel(cx);
    assert!(!hidden.0);
    desk.begins(stage.folder.path(), cx);
    assert_eq!(panel(cx), hidden, "a hidden panel stays hidden");

    desk.is_ready(first, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.end_session(first, cx));
    frame(cx);
    cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            assert!(cockpit.resume_session(first, window, cx));
        });
    });
    frame(cx);
    assert_eq!(
        panel(cx),
        hidden,
        "and a session that runs again leaves it too"
    );

    let shell = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.state().projects()[0].id;
            let choices = Choices::default().of(AgentKind::Shell);
            cockpit.start_session(project, choices, window, cx)
        })
    });
    frame(cx);
    assert!(shell.is_some());
    assert_eq!(panel(cx), (true, PanelTab::Terminal), "a shell lives there");
}

#[gpui_kit::test]
fn a_new_session_has_the_keyboard_in_the_message_box(cx: &mut TestAppContext) {
    let stage = Stage::new(ANSWERS);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    cx.update(|window, cx| window.input("fix the total", cx));
    later(cx);
    assert_eq!(support::agent::written(&desk.shell, cx), "fix the total");
    desk.is_ready(id, cx);
    write(cx, "", "enter");
    until(cx, "the message to arrive", |_| stage.typed().len() == 1);
}
