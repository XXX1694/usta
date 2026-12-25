use std::time::Duration;

use ade_bridge::readiness::{Account, ClaudeCode, Readiness};
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::mac::{Mac, SIGNED_IN, passes, until};
use crate::support::{frame, open};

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

fn step_screen(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> String {
    cockpit.read_with(cx, |cockpit, cx| {
        cockpit.step_screen(cx).unwrap_or_default()
    })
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

fn told(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| {
        let found = window.try_find(id);
        found
            .and_then(|found| found.label().map(str::to_owned))
            .unwrap_or_default()
    })
}

#[gpui_kit::test]
fn the_browser_is_the_first_thing_a_sign_in_speaks_of(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.answers_steps_with("echo 'Paste code here if prompted > '; read forever");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.sign_in(window, cx));
    });
    until(cx, "the command", |cx| {
        step_screen(&cockpit, cx).contains("Paste code here")
    });
    assert_eq!(told(cx, ids::STEP_TITLE), "Go on in your browser");
    let tops = cx.update(|window, _| {
        [
            ids::STEP_TITLE,
            ids::STEP_STATE,
            ids::STEP_TERMINAL,
            ids::STEP_COMMAND,
        ]
        .map(|id| window.find(id).bounds().top())
    });
    assert!(tops.is_sorted(), "{tops:?}");
}

#[gpui_kit::test]
fn a_look_after_the_installer_says_what_it_looks_at_and_offers_no_cancel(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo Installing");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
    });
    frame(cx);
    assert!(
        shows(cx, ids::STEP_CANCEL),
        "a running installer can be left"
    );
    until(cx, "its end", |cx| shows(cx, ids::STEP_AGAIN));
    let (state, leaves) = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
        window.render_frame(cx);
        let state = window.find(ids::STEP_STATE).label().map(str::to_owned);
        (state, window.try_find(ids::STEP_CANCEL).is_some())
    });
    assert_eq!(state.as_deref(), Some("Checking that it starts…"));
    assert!(!leaves, "there is nothing to cancel");
}

#[gpui_kit::test]
fn an_installer_that_takes_long_is_counted_and_shows_another_way(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.answers_steps_with("echo Installing; read forever");
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    check(&cockpit, cx);
    settled(&cockpit, cx);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.install_claude(window, cx));
    });
    frame(cx);
    assert!(shows(cx, ids::STEP_WAITED), "the wait is counted at once");
    assert!(!shows(cx, ids::STEP_SLOW));
    for _ in 0..92 {
        cx.executor().advance_clock(Duration::from_secs(1));
        frame(cx);
    }
    assert!(shows(cx, ids::STEP_SLOW));
    assert!(shows(cx, ids::STEP), "nothing is taken away");
    cx.update(|window, cx| window.click(ids::STEP_COPY, cx));
    frame(cx);
    let copied = cx.update(|_, cx| cx.read_from_clipboard()?.text());
    assert_eq!(copied, Some(told(cx, ids::STEP_COMMAND)));
}
