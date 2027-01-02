use ade_project::{Document, Kit, KitKind, model_in};
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use ade_ui::project::knowledge::Fold;
use ade_ui::trash::Trash;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ScrollDelta, TestAppContext, VisualTestContext, point, px, size};
use tempfile::TempDir;

use crate::support::settings::{Desk, click, desk, typed};
use crate::support::{frame, open};

const PAGE: f32 = 4000.;
const ROUND: f32 = 14.;

fn unfold(desk: &Desk, cx: &mut VisualTestContext) {
    desk.view.update(cx, |view, cx| {
        view.unfold_knowledge(Fold::Agents, cx);
        view.unfold_knowledge(Fold::Skills, cx);
    });
    frame(cx);
}

fn save(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let to_the_end = ScrollDelta::Pixels(point(px(0.), px(-PAGE)));
        window.scroll(ids::PROJECT_SCROLL, to_the_end, cx);
    });
    frame(cx);
    click(ids::KIT_SAVE, cx);
}

#[gpui_kit::test]
fn agents_and_skills_are_added_edited_and_imported(cx: &mut TestAppContext) {
    let bin = TempDir::new().unwrap();
    cx.update(|cx| cx.set_global(Trash::Folder(bin.path().to_path_buf())));
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    unfold(&desk, cx);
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
    save(cx);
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
    save(cx);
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
    save(cx);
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
    std::fs::write(
        prompts.path().join("release-notes.md"),
        "Another prompt that happens to have the name of a skill of the project.\n",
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
    let kept = desk.file(".claude/skills/release-notes/SKILL.md");
    assert!(kept.contains("List what changed for users."), "{kept}");
    assert!(kit.has(KitKind::Skill, "release-notes-2"));

    let script = ".claude/skills/release-notes/scripts/notes.sh";
    std::fs::create_dir_all(desk.folder.path().join(script).parent().unwrap()).unwrap();
    std::fs::write(desk.folder.path().join(script), "echo notes\n").unwrap();
    let renamed = Document::new(
        "changelog",
        "Writes release notes from the merged changes.",
        "List what changed for users.",
    );
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.save_kit_items(
            desk.project,
            KitKind::Skill,
            vec![renamed],
            Some("release-notes".to_owned()),
            false,
            cx,
        );
    });
    frame(cx);
    assert!(!kit.has(KitKind::Skill, "release-notes"));
    assert!(kit.has(KitKind::Skill, "changelog"));
    assert_eq!(
        desk.file(".claude/skills/changelog/scripts/notes.sh"),
        "echo notes\n"
    );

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
    assert!(
        bin.path().join("sql-reviewer/SKILL.md").is_file(),
        "a removed skill waits in the Trash"
    );
    cx.update(|window, _| {
        assert!(
            window
                .try_find(ids::kit_row("skill", "sql-reviewer"))
                .is_none()
        );
        assert!(
            window
                .try_find(ids::kit_row("skill", "changelog"))
                .is_some()
        );
    });
}

#[gpui_kit::test]
fn the_model_of_an_agent_is_seen_in_its_row_and_changed_in_its_editor(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    unfold(&desk, cx);
    desk.view.update(cx, |view, cx| {
        let project = desk.project;
        view.add_from_library(project, KitKind::Agent, "qa".to_owned(), cx);
    });
    frame(cx);
    let kit = Kit::of_project(desk.folder.path());
    let model = || model_in(&kit.read(KitKind::Agent, "qa").unwrap().extra);
    assert_eq!(model().as_deref(), Some("haiku"));
    let setup = desk.setup(cx);
    assert_eq!(setup.kit[0].model.as_deref(), Some("haiku"));

    click(ids::kit_edit("agent", "qa"), cx);
    cx.update(|window, _| assert!(window.try_find(ids::KIT_MODEL).is_some()));
    desk.view
        .update(cx, |view, cx| view.choose_kit_model(Some("sonnet"), cx));
    save(cx);
    assert_eq!(model().as_deref(), Some("sonnet"));

    click(ids::kit_edit("agent", "qa"), cx);
    desk.view
        .update(cx, |view, cx| view.choose_kit_model(None, cx));
    save(cx);
    assert_eq!(model(), None);
}

#[gpui_kit::test]
fn a_folder_without_prompts_is_told_beside_the_button(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    unfold(&desk, cx);
    let nothing = TempDir::new().unwrap();
    let folder = nothing.path().to_path_buf();
    desk.view.update_in(cx, |view, window, cx| {
        view.import_prompts(folder, window, cx);
    });
    frame(cx);
    cx.update(|window, _| {
        let button = window.find(ids::knowledge_tools(KitKind::Skill)).bounds();
        let note = window.find(ids::KIT_NOTE).bounds();
        assert!(note.top() >= button.bottom(), "{button:?} {note:?}");
    });
}

#[gpui_kit::test]
fn the_cut_of_a_scrolled_page_keeps_clear_of_its_round_corners(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, |_| {}, cx);
    desk.show(ProjectTab::Kit, cx);
    unfold(&desk, cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    cx.update(|window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), px(-PAGE)));
        window.scroll(ids::PROJECT_SCROLL, down, cx);
    });
    frame(cx);
    cx.update(|window, _| {
        let page = window.find(ids::PROJECT_SCROLL).bounds();
        let cut = window.find(ids::PAGE_EDGE).bounds();
        assert!(
            cut.left() >= page.left() + px(ROUND) && cut.right() <= page.right() - px(ROUND),
            "{cut:?} reaches a round corner of {page:?}"
        );
    });
}
