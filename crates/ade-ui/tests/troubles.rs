#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::{AgentStatus, BusEvent, Project, Store};
use ade_ui::toasts;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::repo::{commit_all, write};
use support::yard::desk;
use support::{cockpit, feed, open, open_session, project, session, wait_until};

const SETTINGS: &str = ".claude/settings.local.json";

fn installer(home: &Path) -> Installer {
    Installer::new(Forwarder::at(home)).respecting(home.join("no-user-settings.json"))
}

fn said(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .collect()
    })
}

fn wait_for_toast(cx: &mut VisualTestContext, about: &str) {
    wait_until(cx, about, |cx| {
        said(cx).iter().any(|message| message.contains(about))
    });
}

#[gpui_kit::test]
fn hooks_that_cannot_be_installed_or_removed_are_said(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let settings = Installer::settings_path(folder.path());
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(&settings, "{ not json").unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_hooks(installer(home.path()), cx)
    });

    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", folder.path()), cx)
    });
    wait_until(cx, "the mistake to be found", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.fault_of_project(project).is_some())
    });
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.hook_health(project), Some(Health::Unreadable));
        let fault = cockpit.fault_of_project(project).unwrap();
        assert!(fault.advice().contains(SETTINGS), "{}", fault.advice());
        assert_eq!(fault.answer(), Some("Open the file"));
    });

    cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
    wait_for_toast(cx, "They do nothing without Usta. To remove them, open");
}

#[gpui_kit::test]
fn a_worktree_without_hooks_is_said(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    write(&desk.repo.root, SETTINGS, "{ not json");
    commit_all(&desk.repo.root, "settings that cannot be read");
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.use_hooks(installer(home.path()), cx)
    });

    assert!(desk.start("usta/first", cx));
    desk.started(None, cx);

    wait_for_toast(cx, "will not show what the agent does there");
}

#[gpui_kit::test]
fn a_history_that_cannot_be_read_is_said_and_read_again_on_the_next_visit(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&database).unwrap());
    let dropped = Command::new("/usr/bin/sqlite3")
        .arg(&database)
        .arg("DROP TABLE trace_events")
        .status()
        .unwrap();
    assert!(dropped.success());
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    let harbor = project("harbor_app");
    let chat = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let id = chat.id;
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(chat)),
        ],
    );

    open_session(&shell, cx, id);
    wait_for_toast(cx, "Open the session again");
    cx.update(|_, cx| toasts::dismiss(1, cx));
    assert!(said(cx).is_empty());

    open_session(&shell, cx, id);
    wait_for_toast(cx, "Open the session again");
}
