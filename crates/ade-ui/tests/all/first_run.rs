use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId};
use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::{Shell, demo, ids, new_session};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, Pixels, TestAppContext, VisualTestContext, px};
use tempfile::TempDir;

use crate::support::agent::written;
use crate::support::island;
use crate::support::keys::{bind, has_focus, press};
use crate::support::mac::{API_KEY, Mac, SIGNED_IN, until};
use crate::support::pointer::drop_on;
use crate::support::wakeups::pass;
use crate::support::{self, agent_says, agent_screen, feed, frame, open, project, session};

const VERSION: &str = "2.1.357 (Claude Code)";
const SIDEBAR: f32 = 264.;

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn click(cx: &mut VisualTestContext, id: impl Into<ElementId>) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

fn arrive<'a>(
    mac: &Mac,
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, Entity<Cockpit>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    bind(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the first look", |cx| {
        cockpit.read_with(cx, |cockpit, _| !cockpit.is_checking_readiness())
    });
    frame(cx);
    (shell, cockpit, cx)
}

fn ready_mac() -> Mac {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    mac
}

fn choose(folder: &Path, cx: &mut VisualTestContext) {
    click(cx, ids::HOME_START);
    let folder = folder.to_path_buf();
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(move |_| Some(vec![folder]));
    frame(cx);
}

fn opened(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> Option<SessionId> {
    cockpit.read_with(cx, |cockpit, _| {
        (cockpit.view() == CenterView::Session)
            .then(|| cockpit.selected())
            .flatten()
    })
}

fn headline(cx: &mut VisualTestContext) -> String {
    cx.update(|window, _| {
        let title = window.find(ids::WELCOME_TITLE);
        title.label().unwrap_or_default().to_owned()
    })
}

fn heights(cx: &mut VisualTestContext, button: &'static str) -> [Pixels; 4] {
    let ids = [
        ids::WELCOME_TITLE,
        button,
        ids::WELCOME_PATH,
        ids::WELCOME_DEMO,
    ];
    cx.update(|window, _| ids.map(|id| window.find(id).bounds().origin.y))
}

fn web_shop() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let manifest = r#"{"dependencies":{"react":"19.0.0"}}"#;
    std::fs::write(folder.path().join("package.json"), manifest).unwrap();
    folder
}

#[gpui_kit::test]
fn each_missing_thing_shows_its_own_button_and_goes_when_it_is_there(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (_, _, cx) = arrive(&mac, cx);
    assert!(shows(cx, ids::HOME_WELCOME));
    assert_eq!(headline(cx), "Install Claude Code");
    assert!(shows(cx, ids::WELCOME_INSTALL));
    assert!(!shows(cx, ids::WELCOME_SIGN_IN));

    mac.install("bin", VERSION);
    until(cx, "the sign-in", |cx| shows(cx, ids::WELCOME_SIGN_IN));
    assert_eq!(headline(cx), "Sign in to Claude");
    assert!(shows(cx, ids::welcome_place("Claude Code 2.1.357")));
    assert!(!shows(cx, ids::WELCOME_INSTALL));
    assert!(shows(cx, ids::WELCOME_CONSOLE));

    mac.account("bin", SIGNED_IN);
    until(cx, "the account", |cx| !shows(cx, ids::WELCOME_SIGN_IN));
    assert!(shows(cx, ids::HOME_START));
}

#[gpui_kit::test]
fn nothing_jumps_when_a_step_is_done(cx: &mut TestAppContext) {
    let mac = Mac::new();
    cx.update(|cx| demo::open_through(|| Ok(()), cx));
    let (_, _, cx) = arrive(&mac, cx);
    let first = heights(cx, ids::WELCOME_INSTALL);
    mac.install("bin", VERSION);
    until(cx, "the sign-in", |cx| shows(cx, ids::WELCOME_SIGN_IN));
    assert_eq!(heights(cx, ids::WELCOME_SIGN_IN), first);
    mac.account("bin", SIGNED_IN);
    until(cx, "the project", |cx| shows(cx, ids::HOME_START));
    assert_eq!(heights(cx, ids::HOME_START), first);
}

#[gpui_kit::test]
fn the_first_screen_stands_alone_until_the_chat_opens(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = web_shop();
    let (_, cockpit, cx) = arrive(&mac, cx);
    for id in [ids::SIDEBAR_HOME, ids::SIDEBAR_TOGGLE, ids::FIELD] {
        assert!(!shows(cx, id), "{id}");
    }
    choose(folder.path(), cx);
    until(cx, "the first session", |cx| opened(&cockpit, cx).is_some());
    frame(cx);
    assert!(shows(cx, ids::SIDEBAR_HOME));
    assert!(cockpit.read_with(cx, |cockpit, _| !cockpit.sidebar_hidden()));
    frame(cx);
    let head = cx.update(|window, _| window.find(ids::SIDEBAR_HEAD).bounds());
    assert_eq!(
        head.size.width,
        px(SIDEBAR - island::at_the_side(1440.)),
        "its usual width, not its least"
    );
}

#[gpui_kit::test]
fn a_folder_dropped_on_the_window_is_chosen(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = web_shop();
    let (_, cockpit, cx) = arrive(&mac, cx);
    drop_on(cx, ids::HOME_WELCOME, vec![folder.path().to_path_buf()]);
    until(cx, "the first session", |cx| opened(&cockpit, cx).is_some());
}

#[gpui_kit::test]
fn the_first_look_says_nothing_unless_it_takes_long(cx: &mut TestAppContext) {
    let (_, cx) = open(cx, None);
    frame(cx);
    assert!(shows(cx, ids::WELCOME_PATH));
    assert!(!shows(cx, ids::WELCOME_TITLE));
    cx.executor().advance_clock(Duration::from_secs(1));
    frame(cx);
    assert_eq!(headline(cx), "Looking for Claude Code");
}

#[gpui_kit::test]
fn a_first_screen_at_rest_asks_for_no_frames(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let (_, _, cx) = arrive(&mac, cx);
    pass(90, cx);
    assert_eq!(pass(60, cx), 0);
}

#[gpui_kit::test]
fn who_has_everything_sees_only_the_choice_of_a_project(cx: &mut TestAppContext) {
    for account in [SIGNED_IN, API_KEY] {
        let mac = ready_mac();
        mac.account("bin", account);
        let (_, _, cx) = arrive(&mac, cx);
        assert!(shows(cx, ids::HOME_START));
        assert_eq!(headline(cx), "Choose a project");
        for id in [ids::WELCOME_INSTALL, ids::WELCOME_SIGN_IN] {
            assert!(!shows(cx, id), "{id}");
        }
        assert!(shows(cx, ids::welcome_place("Claude Code 2.1.357")));
    }
}

#[gpui_kit::test]
fn a_chosen_folder_opens_a_chat_with_the_keyboard_in_the_message_box(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = web_shop();
    let (shell, cockpit, cx) = arrive(&mac, cx);
    choose(folder.path(), cx);
    until(cx, "the first session", |cx| {
        opened(&cockpit, cx).is_some_and(|id| agent_screen(&shell, id, cx).contains("ready"))
    });
    assert!(!shows(cx, ids::HOME_WELCOME));
    cx.update(|window, cx| window.input("Say hello", cx));
    frame(cx);
    assert_eq!(written(&shell, cx), "Say hello");
}

#[gpui_kit::test]
fn a_folder_chosen_too_early_waits_for_the_account(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    let folder = web_shop();
    let (_, cockpit, cx) = arrive(&mac, cx);
    drop_on(cx, ids::HOME_WELCOME, vec![folder.path().to_path_buf()]);
    until(cx, "the project", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.first_project().is_some())
    });
    frame(cx);
    assert!(shows(cx, ids::HOME_WELCOME), "the account is still missing");
    assert!(shows(cx, ids::WELCOME_SIGN_IN));
    assert_eq!(opened(&cockpit, cx), None);

    mac.account("bin", SIGNED_IN);
    until(cx, "the session", |cx| opened(&cockpit, cx).is_some());
    assert!(!shows(cx, ids::HOME_WELCOME));
}

#[gpui_kit::test]
fn an_example_lands_in_the_message_box_and_is_not_sent(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = web_shop();
    let (shell, cockpit, cx) = arrive(&mac, cx);
    choose(folder.path(), cx);
    until(cx, "the examples", |cx| shows(cx, ids::first_task(0)));
    let id = opened(&cockpit, cx).unwrap();
    until(cx, "the agent", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    let mode = cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().session(id).unwrap().permission_mode
    });
    agent_says(&shell, cx, id, mode);

    assert!(
        !shows(cx, ids::COMPOSER_BEGINS),
        "an empty box asks nothing"
    );
    click(cx, ids::first_task(1));
    until(cx, "the word about Enter", |cx| {
        shows(cx, ids::COMPOSER_BEGINS)
    });
    let site = written(&shell, cx);
    assert!(site.contains("Open the site"), "{site}");
    click(cx, ids::first_task(0));
    let explain = written(&shell, cx);
    assert!(
        explain.starts_with("Explain what this project does"),
        "{explain}"
    );
    assert!(!explain.contains("Open the site"), "one example at a time");

    cockpit.read_with(cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(id);
        assert!(timeline.is_none_or(|timeline| timeline.items().is_empty()));
    });
    assert!(!agent_screen(&shell, id, cx).contains("Explain"));
}

#[gpui_kit::test]
fn words_of_the_person_are_kept_when_an_example_is_added(cx: &mut TestAppContext) {
    let mac = ready_mac();
    let folder = tempfile::tempdir().unwrap();
    let (shell, _, cx) = arrive(&mac, cx);
    choose(folder.path(), cx);
    until(cx, "examples for an empty folder", |cx| {
        cx.update(|window, _| {
            window
                .try_find(ids::first_task(0))
                .and_then(|task| task.label().map(str::to_owned))
                .is_some_and(|label| label.contains("web page"))
        })
    });
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("In Kazakh.", cx);
    });
    frame(cx);
    click(cx, ids::first_task(0));
    let text = written(&shell, cx);
    assert!(text.starts_with("In Kazakh.\n"), "{text}");
}

#[gpui_kit::test]
fn the_one_action_has_the_keyboard_at_once(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo Installing; read forever");
    let (_, cockpit, cx) = arrive(&mac, cx);
    assert!(has_focus(cx, ids::WELCOME_INSTALL));
    press(cx, "enter");
    until(cx, "the installer", |cx| {
        cockpit.read_with(cx, |cockpit, cx| {
            cockpit
                .step_screen(cx)
                .is_some_and(|screen| screen.contains("Installing"))
        })
    });

    let ready = ready_mac();
    let (_, _, cx) = arrive(&ready, cx);
    assert!(has_focus(cx, ids::HOME_START));
    press(cx, "enter");
    assert!(cx.did_prompt_for_paths());
}

#[gpui_kit::test]
fn a_person_with_sessions_is_not_welcomed_again(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (shell, _, cx) = arrive(&mac, cx);
    let harbor = project("harbor_app");
    let done = session(&harbor, "Currency picker", AgentStatus::Done);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Session(Arc::new(done)),
        ],
    );
    assert!(!shows(cx, ids::HOME_WELCOME));
    assert!(shows(cx, ids::HOME_NEW_SESSION));
}

#[gpui_kit::test]
fn nothing_is_said_before_the_projects_are_read(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = support::cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.read_the_store(true, cx));
    frame(cx);
    assert!(!shows(cx, ids::HOME_WELCOME));
    cockpit.update(cx, |cockpit, cx| cockpit.read_the_store(false, cx));
    frame(cx);
    assert!(shows(cx, ids::HOME_WELCOME));
}

#[gpui_kit::test]
fn the_demo_opens_beside_and_its_window_says_how_to_leave(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (_, cockpit, cx) = arrive(&mac, cx);
    assert!(!shows(cx, ids::WELCOME_DEMO), "there is no door yet");
    let opened = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&opened);
    cx.update(|window, cx| {
        demo::open_through(
            move || {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(())
            },
            cx,
        );
        window.refresh();
    });
    cockpit.update(cx, |_, cx| cx.notify());
    frame(cx);
    click(cx, ids::WELCOME_DEMO);
    assert_eq!(opened.load(Ordering::SeqCst), 1);
    assert!(!shows(cx, ids::DEMO_STRIP));

    cx.update(|_, cx| demo::stand_here(cx));
    cockpit.update(cx, |_, cx| cx.notify());
    frame(cx);
    assert!(shows(cx, ids::DEMO_STRIP));
    assert!(shows(cx, ids::DEMO_LEAVE));
    cx.update(|window, cx| new_session::open(&cockpit, None, window, cx));
    frame(cx);
    assert!(cx.update(|window, cx| !window.has_active_dialog(cx)));
    press(cx, "cmd-o");
    assert!(!cx.did_prompt_for_paths());
}

#[gpui_kit::test]
fn who_signs_in_elsewhere_is_not_held_at_the_sign_in(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    let (_shell, cockpit, cx) = arrive(&mac, cx);
    assert_eq!(headline(cx), "Sign in to Claude");
    click(cx, "welcome-go-on");
    assert_eq!(headline(cx), "Choose a project");
    let folder = web_shop();
    choose(folder.path(), cx);
    until(cx, "the chat", |cx| opened(&cockpit, cx).is_some());
    frame(cx);
    assert!(
        !shows(cx, ids::SESSION_NOTICE),
        "the person said that the account is fine"
    );
}
