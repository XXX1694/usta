#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentStatus, SessionId};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

use support::agent::written;
use support::failing::{Desk, Stage, presses};
use support::mac::until;
use support::newcomer::Newcomer;
use support::repo::{commit_all, git, write};
use support::{frame, later, open_session, wait_until};

const ASKS_IN_A_TURN: &str = r#"start; hear; prompt
tell Notification ',"message":"Claude needs your permission to use Bash","notification_type":"permission_prompt"'
hear
while [ ! -f "$stage/answered" ]; do sleep 0.02; done
tell PreToolUse ',"tool_name":"Bash","tool_input":{"command":"ls"},"tool_use_id":"toolu_1"'
while [ ! -f "$stage/over" ]; do sleep 0.02; done
answer "Done."; hear; hear; prompt; rest
"#;

fn panel(desk: &Desk, cx: &mut VisualTestContext) -> (bool, PanelTab) {
    desk.cockpit.read_with(cx, |cockpit, _| {
        (cockpit.panel_shown(), cockpit.panel_tab())
    })
}

fn types_there(desk: &Desk, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| desk.cockpit.read(cx).types_in_a_terminal(window, cx))
}

fn is_asked_in_a_turn(stage: &Stage, desk: &Desk, cx: &mut VisualTestContext) -> SessionId {
    cx.simulate_resize(size(px(1440.), px(900.)));
    let id = desk.begins(stage.folder.path(), cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    wait_until(cx, "the question", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::NeedsYou
    });
    frame(cx);
    id
}

fn says_yes_there(cx: &mut VisualTestContext) {
    presses(ids::SESSION_NOTICE_MAIN, cx);
    cx.update(|window, cx| {
        window.input("1", cx);
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
}

#[gpui_kit::test]
fn a_message_that_goes_elsewhere_leaves_the_open_session_alone(cx: &mut TestAppContext) {
    let mut newcomer = Newcomer::begins(cx, (1440., 900.), false);
    let (first, cx) = (newcomer.id, &mut *newcomer.cx);
    newcomer.desk.says("fix the total", cx);
    until(cx, "the question", |cx| {
        !support::failing::headline(cx).is_empty()
    });
    presses(ids::SESSION_NOTICE_MAIN, cx);
    newcomer.stage.config(true);
    newcomer.stage.plays("start; rest\n");
    let folder = newcomer.stage.folder.path().to_path_buf();
    let second = newcomer.desk.begins(&folder, cx);
    newcomer.desk.is_ready(second, cx);
    assert_eq!(panel(&newcomer.desk, cx), (true, PanelTab::Terminal));

    let terminal = newcomer.desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.running_agent(first, cx).unwrap()
    });
    for _ in 0..2 {
        terminal.update(cx, |terminal, cx| terminal.type_text("\r", cx));
    }
    until(cx, "the message to go", |_| {
        newcomer.stage.typed().contains(&"fix the total".to_owned())
    });
    frame(cx);
    assert_eq!(panel(&newcomer.desk, cx), (true, PanelTab::Terminal));

    open_session(&newcomer.desk.shell, cx, first);
    newcomer.desk.says("then add tests", cx);
    until(cx, "the next message of its own session", |cx| {
        !panel(&newcomer.desk, cx).0
    });
}

#[gpui_kit::test]
fn a_terminal_is_not_taken_from_under_typing_hands(cx: &mut TestAppContext) {
    let stage = Stage::new(ASKS_IN_A_TURN);
    let (desk, cx) = stage.opens(cx);
    let id = is_asked_in_a_turn(&stage, &desk, cx);
    desk.says("then add tests", cx);
    says_yes_there(cx);
    stage.mac.write("bin/answered", "");
    until(cx, "the work to go on", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Working && !types_there(&desk, cx)
    });
    cx.update(|window, cx| {
        let cockpit = desk.cockpit.clone();
        cockpit.update(cx, |cockpit, cx| {
            cockpit
                .terminals()
                .clone()
                .update(cx, |terminals, cx| terminals.focus_active(id, window, cx));
        });
        window.input("my own words", cx);
        window.press("enter", cx);
    });
    frame(cx);
    assert!(types_there(&desk, cx));
    stage.mac.write("bin/over", "");
    until(cx, "the queued message to go", |_| {
        stage.typed().iter().any(|said| said == "then add tests")
    });
    frame(cx);
    assert_eq!(panel(&desk, cx), (true, PanelTab::Terminal));
    assert!(types_there(&desk, cx), "his keys still arrive there");
}

#[gpui_kit::test]
fn the_keyboard_stays_in_the_commit_message_when_a_question_ends(cx: &mut TestAppContext) {
    let stage = Stage::new(ASKS_IN_A_TURN);
    let root = stage.folder.path().to_path_buf();
    git(&root, &["init", "--quiet"]);
    write(&root, "cart.js", "one\n");
    commit_all(&root, "a shop");
    write(&root, "cart.js", "two\n");
    let (desk, cx) = stage.opens(cx);
    let id = is_asked_in_a_turn(&stage, &desk, cx);
    says_yes_there(cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    until(cx, "the changes", |cx| {
        cx.update(|window, _| window.try_find(ids::CHANGES_MESSAGE).is_some())
    });
    cx.update(|window, cx| {
        window.click(ids::CHANGES_MESSAGE, cx);
        window.input("count the", cx);
    });
    frame(cx);
    stage.mac.write("bin/answered", "");
    until(cx, "the work to go on", |cx| {
        desk.session(id, cx).agent_status == AgentStatus::Working
    });
    frame(cx);
    cx.update(|window, cx| window.input(" items", cx));
    frame(cx);
    assert_eq!(written(&desk.shell, cx), "", "his words went elsewhere");
}
