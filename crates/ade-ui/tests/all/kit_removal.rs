use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use ade_ui::ids;
use ade_ui::project::ProjectTab;
use ade_ui::project::knowledge::Fold;
use ade_ui::trash::Trash;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::settings::{Desk, click, desk};
use crate::support::{frame, open};

const SKILL: &str = "---\nname: notes\ndescription: Notes\n---\nbody\n";
const AGENT: &str = "---\nname: helper\ndescription: Helps\n---\nbody\n";

fn written(file: &Path, text: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn unfolded(desk: &Desk, cx: &mut VisualTestContext) {
    desk.show(ProjectTab::Kit, cx);
    desk.view.update(cx, |view, cx| {
        view.unfold_knowledge(Fold::Agents, cx);
        view.unfold_knowledge(Fold::Skills, cx);
    });
    frame(cx);
}

fn question(cx: &mut VisualTestContext) -> String {
    let told = ElementId::from(ids::QUESTION_NOTE);
    cx.update(|window, _| {
        let found = window.find(told);
        found.label().map(ToOwned::to_owned).unwrap_or_default()
    })
}

#[gpui_kit::test]
fn a_linked_skill_or_agent_loses_its_link_and_the_question_says_only_that(cx: &mut TestAppContext) {
    let (bin, shared) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    cx.update(|cx| cx.set_global(Trash::Folder(bin.path().to_path_buf())));
    written(&shared.path().join("notes/SKILL.md"), SKILL);
    written(&shared.path().join("helper.md"), AGENT);
    let (shell, cx) = open(cx, None);
    let desk = desk(
        &shell,
        |project| {
            let claude = project.join(".claude");
            fs::create_dir_all(claude.join("skills")).unwrap();
            fs::create_dir_all(claude.join("agents")).unwrap();
            symlink(shared.path().join("notes"), claude.join("skills/notes")).unwrap();
            symlink(
                shared.path().join("helper.md"),
                claude.join("agents/helper.md"),
            )
            .unwrap();
        },
        cx,
    );
    unfolded(&desk, cx);
    for (kind, name, link, kept, told) in [
        (
            "skill",
            "notes",
            ".claude/skills/notes",
            "notes/SKILL.md",
            "Only the link goes, the folder itself stays where it is.",
        ),
        (
            "agent",
            "helper",
            ".claude/agents/helper.md",
            "helper.md",
            "Only the link goes, the file itself stays where it is.",
        ),
    ] {
        click(ids::kit_remove(kind, name), cx);
        assert_eq!(question(cx), told);
        click(ids::QUESTION_ANSWER, cx);
        assert!(fs::symlink_metadata(desk.folder.path().join(link)).is_err());
        assert!(shared.path().join(kept).is_file(), "{kept} stays");
    }
    assert_eq!(fs::read_dir(bin.path()).unwrap().count(), 0);
}

#[gpui_kit::test]
fn what_the_trash_refuses_stays_and_the_page_says_why(cx: &mut TestAppContext) {
    let disk = TempDir::new().unwrap();
    let no_folder = disk.path().join("no-trash-here");
    fs::write(&no_folder, "a file, so nothing can be put into it").unwrap();
    cx.update(|cx| cx.set_global(Trash::Folder(no_folder)));
    let (shell, cx) = open(cx, None);
    let desk = desk(
        &shell,
        |project| written(&project.join(".claude/skills/notes/SKILL.md"), SKILL),
        cx,
    );
    unfolded(&desk, cx);
    click(ids::kit_remove("skill", "notes"), cx);
    assert!(question(cx).contains("goes to the Trash"));
    click(ids::QUESTION_ANSWER, cx);
    assert_eq!(desk.file(".claude/skills/notes/SKILL.md"), SKILL);
    let told = desk.setup(cx).problem.clone().unwrap_or_default();
    assert!(told.starts_with("Not deleted: "), "{told}");
    assert!(!told.contains("cannot write"), "{told}");
    cx.update(|window, _| assert!(window.try_find(ids::PROJECT_PROBLEM).is_some()));
}
