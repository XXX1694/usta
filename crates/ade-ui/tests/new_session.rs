#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::Duration;

use ade_core::{Project, ProjectId};
use ade_project::Ground;
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids, layout_memory, new_session};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::keys::{has_focus, press};
use support::mac::{API_KEY, Mac, SIGNED_IN, SIGNED_OUT, until};
use support::repo::Repo;
use support::{cockpit, frame, open, use_plain_shell, wait_until};

const VERSION: &str = "2.1.357 (Claude Code)";

fn shows(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn start_works(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.find(ids::NEW_SESSION_START).disabled() != Some(true))
}

fn label(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn add(cockpit: &Entity<Cockpit>, root: &Path, cx: &mut VisualTestContext) -> ProjectId {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", root), cx)
    })
}

fn open_form(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| new_session::open(cockpit, None, window, cx));
    frame(cx);
}

fn looked<'a>(
    mac: &Mac,
    folder: &Path,
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, Entity<Cockpit>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the first look", |cx| {
        cockpit.read_with(cx, |cockpit, _| !cockpit.is_checking_readiness())
    });
    add(&cockpit, folder, cx);
    open_form(&cockpit, cx);
    (shell, cockpit, cx)
}

#[gpui_kit::test]
fn a_missing_claude_code_can_be_installed_from_here_and_start_comes_alive(cx: &mut TestAppContext) {
    let mac = Mac::new();
    let folder = tempfile::tempdir().unwrap();
    mac.answers_steps_with("mv \"$HOME/later\" \"$HOME/bin\"");
    mac.install("later", VERSION);
    mac.account("later", SIGNED_IN);
    let (_, _, cx) = looked(&mac, folder.path(), cx);
    assert!(shows(cx, ids::NEW_SESSION_IN_THE_WAY));
    assert_eq!(label(cx, ids::NEW_SESSION_MEND), "Install");
    assert!(!start_works(cx));
    assert!(has_focus(cx, ids::NEW_SESSION_MEND));

    press(cx, "enter");
    until(cx, "the installer to be done", |cx| {
        !shows(cx, ids::NEW_SESSION_IN_THE_WAY) && !shows(cx, ids::STEP)
    });
    assert!(start_works(cx));
    assert_eq!(label(cx, ids::NEW_SESSION_START), "Start");
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_signed_out_person_is_told_here_and_may_start_anyway(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    let folder = tempfile::tempdir().unwrap();
    let (_, _, cx) = looked(&mac, folder.path(), cx);
    assert_eq!(label(cx, ids::NEW_SESSION_MEND), "Sign in");
    assert!(shows(cx, ids::NEW_SESSION_CONSOLE));
    assert_eq!(label(cx, ids::NEW_SESSION_START), "Start anyway");
    assert!(start_works(cx));

    mac.account("bin", SIGNED_IN);
    until(cx, "the account to be noticed", |cx| {
        !shows(cx, ids::NEW_SESSION_IN_THE_WAY)
    });
    assert_eq!(label(cx, ids::NEW_SESSION_START), "Start");
}

#[gpui_kit::test]
fn somebody_who_signed_out_elsewhere_is_told_when_the_form_opens(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    let folder = tempfile::tempdir().unwrap();
    let (_, cockpit, cx) = looked(&mac, folder.path(), cx);
    assert!(!shows(cx, ids::NEW_SESSION_IN_THE_WAY));
    cx.update(|window, cx| window.close_dialog(cx));
    frame(cx);

    mac.account("bin", SIGNED_OUT);
    open_form(&cockpit, cx);
    until(cx, "the word about the account", |cx| {
        shows(cx, ids::NEW_SESSION_MEND)
    });
    assert_eq!(label(cx, ids::NEW_SESSION_MEND), "Sign in");
}

#[gpui_kit::test]
fn an_api_key_needs_no_word_here(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", API_KEY);
    let folder = tempfile::tempdir().unwrap();
    let (_, _, cx) = looked(&mac, folder.path(), cx);
    assert!(!shows(cx, ids::NEW_SESSION_IN_THE_WAY));
    assert!(start_works(cx));
}

#[gpui_kit::test]
fn a_slow_shell_is_named_and_blocks_nobody(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.is_slow(true);
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.wait_for_the_shell(Duration::from_millis(100));
        cockpit.check_readiness(cx);
    });
    add(&cockpit, folder.path(), cx);
    open_form(&cockpit, cx);
    until(cx, "the word about the shell", |cx| {
        shows(cx, ids::NEW_SESSION_IN_THE_WAY)
    });
    assert!(!shows(cx, ids::NEW_SESSION_MEND), "there is nothing to do");
    assert!(start_works(cx));
}

#[gpui_kit::test]
fn the_rare_choices_are_folded_into_one_line_and_stay_as_left(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    add(&cockpit, folder.path(), cx);
    open_form(&cockpit, cx);
    let line = label(cx, ids::NEW_SESSION_CHOICES);
    assert_eq!(line, "Claude Code · Opus · High · Auto");
    assert!(!shows(cx, ids::NEW_SESSION_MODEL));

    cx.update(|window, cx| window.click(ids::NEW_SESSION_CHOICES, cx));
    frame(cx);
    for id in [
        ids::NEW_SESSION_MODEL,
        ids::NEW_SESSION_EFFORT,
        ids::NEW_SESSION_MODE,
        ids::NEW_SESSION_ORCHESTRATOR,
    ] {
        assert!(shows(cx, id), "{id}");
    }
    assert!(cx.update(|_, cx| layout_memory::current(cx).every_choice));

    cx.update(|window, cx| window.close_dialog(cx));
    frame(cx);
    open_form(&cockpit, cx);
    assert!(shows(cx, ids::NEW_SESSION_MODEL), "it opens as it was left");
    cx.update(|window, cx| window.click(ids::NEW_SESSION_FEWER, cx));
    frame(cx);
    assert!(!shows(cx, ids::NEW_SESSION_MODEL));
}

fn told(cx: &mut VisualTestContext) -> bool {
    let id = ids::fault(ids::NEW_SESSION_FAULT);
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn stands_on(
    cockpit: &Entity<Cockpit>,
    ground: Option<Ground>,
    cx: &mut VisualTestContext,
) -> ProjectId {
    let project = cockpit.update(cx, |cockpit, cx| {
        let project = cockpit.state().projects()[0].id;
        cockpit.learn_ground(project, ground, cx);
        project
    });
    frame(cx);
    project
}

#[gpui_kit::test]
fn a_folder_that_is_gone_is_told_here_and_start_waits_for_it(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    let folder = tempfile::tempdir().unwrap();
    let (_shell, cockpit, cx) = looked(&mac, folder.path(), cx);
    assert!(start_works(cx) && !told(cx));

    stands_on(&cockpit, Some(Ground::Gone), cx);
    assert!(told(cx));
    assert!(!start_works(cx));

    stands_on(&cockpit, Some(Ground::InTheCloud), cx);
    assert!(start_works(cx) && !told(cx), "it only slows an agent down");
    stands_on(&cockpit, None, cx);
    assert!(start_works(cx) && !told(cx));
}

#[gpui_kit::test]
fn a_missing_account_is_told_before_the_folder_and_never_both(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    let folder = tempfile::tempdir().unwrap();
    let (_shell, cockpit, cx) = looked(&mac, folder.path(), cx);
    stands_on(&cockpit, Some(Ground::ReadOnly), cx);
    assert!(shows(cx, ids::NEW_SESSION_IN_THE_WAY));
    assert!(!told(cx));
    assert!(!start_works(cx));

    mac.account("bin", SIGNED_IN);
    until(cx, "the folder to be told next", |cx| {
        frame(cx);
        told(cx) && !shows(cx, ids::NEW_SESSION_IN_THE_WAY)
    });
}

#[gpui_kit::test]
fn a_worktree_is_offered_only_after_the_first_commit(cx: &mut TestAppContext) {
    let bare = tempfile::tempdir().unwrap();
    let made = std::process::Command::new("/usr/bin/git")
        .args(["init", "-q"])
        .current_dir(bare.path())
        .status()
        .unwrap();
    assert!(made.success());
    let repo = Repo::new();
    let home = tempfile::tempdir().unwrap();
    for (root, offered) in [(bare.path(), false), (repo.root.as_path(), true)] {
        let (shell, cx) = open(cx, None);
        use_plain_shell(&shell, cx);
        let cockpit = cockpit(&shell, cx);
        let kept = home.path().to_path_buf();
        cockpit.update(cx, |cockpit, _| cockpit.use_worktrees(Some(kept)));
        let project = add(&cockpit, root, cx);
        open_form(&cockpit, cx);
        wait_until(cx, "the look at the repository", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                cockpit
                    .worktrees(project)
                    .is_some_and(|known| known.repository)
            })
        });
        assert_eq!(shows(cx, ids::NEW_SESSION_PLACE), offered, "{root:?}");
    }
}
