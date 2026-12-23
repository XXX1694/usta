#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::readiness::{Account, ClaudeCode, Method, Readiness, Silence};
use ade_core::{AgentKind, AgentStatus, BusEvent};
use ade_ui::cockpit::{Availability, Cockpit};
use ade_ui::ids;
use ade_ui::terminals::CliVersion;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, WindowVisibility};

use support::mac::{API_KEY, Mac, SIGNED_IN, SIGNED_OUT, passes, until};
use support::{feed, frame, open, project, session};

const LONG: Duration = Duration::from_secs(60);
const VERSION: &str = "2.1.357 (Claude Code)";

fn known(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> Readiness {
    cockpit.read_with(cx, |cockpit, _| cockpit.readiness().clone())
}

fn check(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
}

fn becomes(
    cockpit: &Entity<Cockpit>,
    what: &str,
    cx: &mut VisualTestContext,
    wanted: impl Fn(&Readiness) -> bool,
) {
    until(cx, what, |cx| wanted(&known(cockpit, cx)));
}

fn settled(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    until(cx, "the look to end", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            !cockpit.is_checking_readiness() && cockpit.readiness().claude != ClaudeCode::Checking
        })
    });
}

fn shows(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

#[gpui_kit::test]
fn claude_code_that_appears_is_noticed_without_a_restart(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    assert_eq!(known(&cockpit, cx), Readiness::default());

    check(&cockpit, cx);
    becomes(&cockpit, "nothing to be found", cx, |known| {
        known.claude == ClaudeCode::Missing
    });
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(
            cockpit.availability(AgentKind::Claude),
            Availability::Missing
        );
    });

    mac.install("bin", VERSION);
    becomes(&cockpit, "claude to be noticed", cx, |known| {
        matches!(known.claude, ClaudeCode::Found(_)) && known.account == Account::SignedOut
    });
    mac.account("bin", SIGNED_IN);
    becomes(&cockpit, "the account to be noticed", cx, |known| {
        known.is_settled()
    });
    let plan = Method::Subscription(Some("max".to_owned()));
    assert_eq!(known(&cockpit, cx).account, Account::SignedIn(plan));
}

#[gpui_kit::test]
fn the_models_follow_a_version_that_is_learned_later(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    let version = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, cx| {
            cockpit.terminals().read(cx).claude_version()
        })
    };
    check(&cockpit, cx);
    settled(&cockpit, cx);
    assert_eq!(version(cx), None);
    mac.install("bin", VERSION);
    until(cx, "the version", |cx| version(cx).is_some());
    assert_eq!(version(cx), CliVersion::parse("2.1.357"));
}

#[gpui_kit::test]
fn an_install_the_shell_does_not_see_starts_from_its_place(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let place = mac.install(".local/bin", VERSION);
    mac.account(".local/bin", SIGNED_IN);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    becomes(&cockpit, "the hidden claude", cx, Readiness::is_settled);

    let known = known(&cockpit, cx);
    assert_eq!(
        known.claude.installed().unwrap().aside.as_deref(),
        Some(place.as_path())
    );
    let work = tempfile::tempdir().unwrap();
    let id = support::agent::start(&cockpit, work.path(), cx);
    until(cx, "the agent to start", |cx| {
        support::agent_screen(&shell, id, cx).contains("ready")
    });
    let line = cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.agent(id).unwrap().command().args[3].clone()
    });
    assert!(
        line.starts_with(&format!("exec {} ", place.display())),
        "{line}"
    );
}

#[gpui_kit::test]
fn an_api_key_is_an_account(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", API_KEY);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    becomes(&cockpit, "the key", cx, Readiness::is_settled);
    assert_eq!(
        known(&cockpit, cx).account,
        Account::SignedIn(Method::ApiKey)
    );
}

#[gpui_kit::test]
fn an_old_claude_code_is_named_and_not_asked_for_the_account(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", "2.1.151 (Claude Code)");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    assert!(matches!(
        known(&cockpit, cx).claude,
        ClaudeCode::Outdated(_)
    ));
    assert!(!mac.asked().contains("auth status"));
}

#[gpui_kit::test]
fn signing_out_while_usta_is_open_is_noticed_when_somebody_asks(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    becomes(&cockpit, "everything", cx, Readiness::is_settled);

    mac.account("bin", SIGNED_OUT);
    passes(LONG, cx);
    assert!(known(&cockpit, cx).is_ready());
    check(&cockpit, cx);
    becomes(&cockpit, "the sign out", cx, |known| {
        known.account == Account::SignedOut
    });
}

#[gpui_kit::test]
fn a_ready_window_asks_nothing(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    becomes(&cockpit, "everything", cx, Readiness::is_settled);
    settled(&cockpit, cx);
    let asked = mac.questions();
    passes(LONG * 5, cx);
    assert_eq!(mac.questions(), asked);
}

#[gpui_kit::test]
fn what_is_missing_is_looked_for_only_while_somebody_waits_for_it(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    let first = mac.questions();
    passes(Duration::from_secs(10), cx);
    let waited = mac.questions();
    assert!(waited > first, "the welcome waits for it");

    cx.simulate_visibility_change(WindowVisibility::Hidden);
    passes(LONG, cx);
    let hidden = mac.questions();
    passes(LONG, cx);
    assert_eq!(mac.questions(), hidden, "nobody sees a hidden window");
    cx.simulate_visibility_change(WindowVisibility::Visible);
    until(cx, "the window to look again", |_| mac.questions() > hidden);

    let harbor = project("harbor_app");
    let resting = session(&harbor, "Currency picker", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(resting)),
    ];
    feed(&shell, cx, events);
    passes(LONG, cx);
    settled(&cockpit, cx);
    let at_rest = mac.questions();
    passes(LONG, cx);
    assert_eq!(
        mac.questions(),
        at_rest,
        "a person with sessions waits for nothing"
    );

    let watching = cockpit.update(cx, |cockpit, cx| cockpit.watch_readiness(cx));
    passes(LONG, cx);
    let watched = mac.questions();
    assert!(watched > at_rest);
    drop(watching);
    settled(&cockpit, cx);
    passes(LONG, cx);
    let left = mac.questions();
    passes(LONG, cx);
    assert_eq!(mac.questions(), left);
}

#[gpui_kit::test]
fn a_look_that_learns_nothing_draws_nothing(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    let told = Rc::new(Cell::new(0));
    let heard = told.clone();
    let _watching = cx.update(|_, cx| cx.observe(&cockpit, move |_, _| heard.set(heard.get() + 1)));
    let asked = mac.questions();
    passes(Duration::from_secs(20), cx);
    assert!(mac.questions() > asked);
    assert_eq!(told.get(), 0);
}

#[gpui_kit::test]
fn nobody_is_waited_for_forever(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    cx.executor().advance_clock(Duration::from_secs(31 * 60));
    settled(&cockpit, cx);
    let tired = mac.questions();
    passes(LONG * 2, cx);
    assert_eq!(mac.questions(), tired);

    cx.deactivate_window();
    cx.update(|window, _| window.activate_window());
    until(cx, "a look when the person is back", |_| {
        mac.questions() > tired
    });
}

#[gpui_kit::test]
fn a_shell_that_does_not_answer_is_said_and_asked_again(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    mac.is_slow(true);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    cockpit.update(cx, |cockpit, _| {
        cockpit.wait_for_the_shell(Duration::from_millis(200));
    });
    check(&cockpit, cx);
    settled(&cockpit, cx);
    let silent = known(&cockpit, cx).claude;
    assert_eq!(silent, ClaudeCode::Silent(Silence::Shell));
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(
            cockpit.availability(AgentKind::Claude),
            Availability::Unknown
        );
    });
    mac.is_slow(false);
    becomes(&cockpit, "the shell", cx, Readiness::is_settled);
}

#[gpui_kit::test]
fn an_installer_runs_on_a_click_and_leaves_when_it_is_done(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo Installing; read go; mv \"$HOME/later\" \"$HOME/bin\"; echo Done");
    mac.install("later", VERSION);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);

    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
    });
    frame(cx);
    assert!(shows(cx, ids::STEP));
    let mut typed = false;
    until(cx, "the installer to leave", |cx| {
        if !typed && step_screen(&cockpit, cx).contains("Installing") {
            cx.simulate_keystrokes("enter");
            typed = true;
        }
        typed && !shows(cx, ids::STEP)
    });
    assert!(matches!(known(&cockpit, cx).claude, ClaudeCode::Found(_)));
}

fn step_screen(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> String {
    cockpit.read_with(cx, |cockpit, cx| {
        cockpit.step_screen(cx).unwrap_or_default()
    })
}

#[gpui_kit::test]
fn the_next_step_can_be_taken_right_after_the_first(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("mv \"$HOME/later\" \"$HOME/bin\"");
    mac.install("later", VERSION);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
    });
    frame(cx);
    until(cx, "the installer to leave", |cx| !shows(cx, ids::STEP));
    mac.answers_steps_with("echo 'Opening your browser'; read forever");
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.sign_in(window, cx));
    });
    until(cx, "the sign-in", |cx| {
        shows(cx, ids::STEP) && step_screen(&cockpit, cx).contains("Opening your browser")
    });
}

#[gpui_kit::test]
fn a_step_can_be_taken_again_while_its_dialog_is_still_leaving(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo Waiting; read forever");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    let install = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
        });
    };
    install(cx);
    frame(cx);
    cx.update(|window, cx| {
        window.click(ids::STEP_CANCEL, cx);
        cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
    });
    passes(Duration::from_secs(5), cx);
    until(cx, "the second try", |cx| {
        shows(cx, ids::STEP) && step_screen(&cockpit, cx).contains("Waiting")
    });
}

#[gpui_kit::test]
fn a_step_that_changed_nothing_stays_and_can_be_tried_again(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo 'curl: (6) Could not resolve host: claude.ai'");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
    });
    until(cx, "the way to try again", |cx| shows(cx, ids::STEP_AGAIN));
    assert!(step_screen(&cockpit, cx).contains("Could not resolve host"));

    mac.install("later", VERSION);
    mac.answers_steps_with("mv \"$HOME/later\" \"$HOME/bin\"");
    cx.update(|window, cx| window.click(ids::STEP_AGAIN, cx));
    until(cx, "the installer to leave", |cx| !shows(cx, ids::STEP));
    assert!(matches!(known(&cockpit, cx).claude, ClaudeCode::Found(_)));
}

#[gpui_kit::test]
fn signing_in_leaves_by_itself_even_while_the_command_still_waits(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.answers_steps_with("echo 'Opening your browser'; read forever");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    becomes(&cockpit, "nobody signed in", cx, |known| {
        known.account == Account::SignedOut
    });
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.sign_in(window, cx));
    });
    until(cx, "the command", |cx| {
        step_screen(&cockpit, cx).contains("Opening your browser")
    });
    mac.account("bin", SIGNED_IN);
    until(cx, "the dialog to leave", |cx| !shows(cx, ids::STEP));
    assert!(known(&cockpit, cx).is_settled());
}

#[gpui_kit::test]
fn a_step_is_taken_once_and_given_up_with_its_program(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo $$ > \"$HOME/pid\"; echo Waiting; read forever");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    for _ in 0..2 {
        cx.update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
        });
        until(cx, "the command", |cx| {
            step_screen(&cockpit, cx).contains("Waiting")
        });
    }
    let pid = std::fs::read_to_string(mac.path("pid")).unwrap();
    cx.update(|window, cx| window.click(ids::STEP_CANCEL, cx));
    until(cx, "the dialog to close", |cx| !shows(cx, ids::STEP));
    until(cx, "its program to end", |_| {
        !std::process::Command::new("/bin/kill")
            .args(["-0", pid.trim()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    });
}
