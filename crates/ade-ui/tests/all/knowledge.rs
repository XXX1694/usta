use std::fs;
use std::path::{Path, PathBuf};

use ade_project::KitKind;
use ade_project::knowledge::{Owner, memory};
use ade_ui::cockpit::Person;
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use ade_ui::project::knowledge::{Fold, Line, Section};
use ade_ui::trash::Trash;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::settings::{Desk, click, desk};
use crate::support::{frame, open};

pub(crate) struct Reader {
    pub(crate) desk: Desk,
    person: TempDir,
}

pub(crate) fn write(folder: &Path, name: &str, text: &str) -> PathBuf {
    let file = folder.join(name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, text).unwrap();
    file
}

pub(crate) fn reader(
    prepare: impl FnOnce(&Path, &Path),
    cx: &mut TestAppContext,
) -> (Reader, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let person = TempDir::new().unwrap();
    let home = person.path().canonicalize().unwrap();
    let desk = desk(&shell, |folder| prepare(folder, &home), cx);
    desk.cockpit.update(cx, |cockpit, _| {
        cockpit.use_person(Some(Person { home, config: None }));
    });
    desk.show(ProjectTab::Kit, cx);
    frame(cx);
    (Reader { desk, person }, cx)
}

impl Reader {
    pub(crate) fn lines(&self, cx: &mut VisualTestContext) -> Vec<Line> {
        frame(cx);
        self.desk
            .view
            .read_with(cx, |view, _| view.knowledge_lines().to_vec())
    }

    fn line(&self, name: &str, cx: &mut VisualTestContext) -> Line {
        let lines = self.lines(cx);
        let found = lines.iter().find(|line| line.name == name);
        found
            .unwrap_or_else(|| panic!("{name} is not told: {lines:#?}"))
            .clone()
    }

    pub(crate) fn press(&self, name: &str, cx: &mut VisualTestContext) {
        let line = self.line(name, cx);
        click(ids::knowledge_row(&line.id), cx);
        frame(cx);
    }

    pub(crate) fn unfold(&self, fold: Fold, cx: &mut VisualTestContext) {
        self.desk
            .view
            .update(cx, |view, cx| view.unfold_knowledge(fold, cx));
        frame(cx);
    }

    fn notes(&self, root: &Path) -> PathBuf {
        let places = ade_project::knowledge::Places::around(root, self.person.path(), None);
        memory(&places).folder
    }
}

pub(crate) fn rewrite(text: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.click(ids::KNOWLEDGE_TEXT, cx);
        window.press("secondary-a", cx);
        window.input(text, cx);
    });
    frame(cx);
}

#[gpui_kit::test]
fn an_agent_with_the_name_of_another_is_removed_alone(cx: &mut TestAppContext) {
    let bin = TempDir::new().unwrap();
    cx.update(|cx| cx.set_global(Trash::Folder(bin.path().to_path_buf())));
    let (reader, cx) = reader(
        |project, _| {
            let text = "---\nname: reviewer\ndescription: Looks\n---\nbody\n";
            for file in ["qa-engineer", "reviewer", "deep/one"] {
                write(project, &format!(".claude/agents/{file}.md"), text);
            }
        },
        cx,
    );
    reader.unfold(Fold::Agents, cx);
    let agents: Vec<Line> = reader
        .lines(cx)
        .into_iter()
        .filter(|line| line.is_inside)
        .collect();
    assert_eq!(agents.len(), 3);
    let removable = agents.iter().filter(|line| line.removal.is_some());
    assert_eq!(
        removable.count(),
        2,
        "one in a folder of its own is only opened"
    );
    click(ids::kit_remove("agent", "qa-engineer"), cx);
    click(ids::QUESTION_ANSWER, cx);
    frame(cx);
    let agents = reader.desk.folder.path().join(".claude/agents");
    assert!(!agents.join("qa-engineer.md").exists());
    assert!(bin.path().join("qa-engineer.md").is_file());
    assert!(agents.join("reviewer.md").exists() && agents.join("deep/one.md").exists());
}

#[gpui_kit::test]
fn everything_a_session_knows_stands_in_one_place_with_its_weight(cx: &mut TestAppContext) {
    let (reader, cx) = reader(
        |project, home| {
            write(project, "CLAUDE.md", &"Run the tests.\n".repeat(40));
            write(
                project,
                ".claude/rules/web.md",
                "---\npaths: [\"src/**\"]\n---\nWeb.\n",
            );
            write(
                project,
                ".claude/agents/tester.md",
                "---\nname: tester\ndescription: Tries it\n---\nx\n",
            );
            write(home, ".claude/CLAUDE.md", "Answer in short sentences.\n");
        },
        cx,
    );
    let rules = reader.line("CLAUDE.md", cx);
    assert_eq!(rules.section, Section::AtStart);
    assert_eq!(rules.label.as_deref(), Some("project"));
    assert_eq!(rules.right.as_deref(), Some("≈ 210"));
    let mine = reader.line("~/.claude/CLAUDE.md", cx);
    assert_eq!(mine.label.as_deref(), Some("mine"));
    let web = reader.line(".claude/rules/web.md", cx);
    assert_eq!(web.section, Section::OnTouch);
    assert_eq!(web.right.as_deref(), Some("src/**"));
    assert!(!reader.lines(cx).iter().any(|line| line.name == "tester"));
    cx.update(|window, _| {
        assert!(window.try_find(ids::KNOWLEDGE_WHOLE).is_some());
        assert!(
            window.try_find(ids::KNOWLEDGE_STRIP).is_none(),
            "no session yet"
        );
    });

    reader.press("Agents", cx);
    assert!(reader.line("tester", cx).is_inside);
    cx.update(|window, _| {
        assert!(window.try_find(ids::kit_new(KitKind::Agent)).is_some());
        assert!(window.try_find(ids::kit_new(KitKind::Skill)).is_none());
        assert!(window.try_find(ids::KIT_IMPORT).is_none());
    });
    reader.unfold(Fold::Usta, cx);
    assert!(
        reader
            .line("Instructions for the lead agent", cx)
            .right
            .is_some()
    );
}

#[gpui_kit::test]
fn my_rule_is_written_in_place_and_a_change_from_outside_is_not_lost(cx: &mut TestAppContext) {
    let (reader, cx) = reader(|project, _| drop(write(project, "CLAUDE.md", "One.\n")), cx);
    let file = reader.desk.folder.path().join("CLAUDE.md");
    reader.press("CLAUDE.md", cx);
    let typed = |text: &str, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.click(ids::KNOWLEDGE_TEXT, cx);
            window.press("secondary-a", cx);
            window.input(text, cx);
        });
        frame(cx);
    };
    typed("Two.\n", cx);
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), "Two.\n");

    typed("Three.\n", cx);
    fs::write(&file, "From outside.\n").unwrap();
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), "From outside.\n");
    cx.update(|window, _| {
        assert!(window.try_find(ids::KNOWLEDGE_SAVE).is_none());
        assert!(window.try_find(ids::KNOWLEDGE_THEIRS).is_some());
    });
    click(ids::KNOWLEDGE_MINE, cx);
    frame(cx);
    assert_eq!(fs::read_to_string(&file).unwrap(), "Three.\n");
}

#[gpui_kit::test]
#[cfg(unix)]
fn a_link_stays_a_link_and_its_target_is_written(cx: &mut TestAppContext) {
    let (reader, cx) = reader(
        |project, _| {
            write(project, "AGENTS.md", "One.\n");
            std::os::unix::fs::symlink("AGENTS.md", project.join("CLAUDE.md")).unwrap();
        },
        cx,
    );
    reader.press("CLAUDE.md", cx);
    cx.update(|window, cx| {
        window.click(ids::KNOWLEDGE_TEXT, cx);
        window.press("secondary-a", cx);
        window.input("Two.\n", cx);
    });
    frame(cx);
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    let root = reader.desk.folder.path();
    let link = fs::symlink_metadata(root.join("CLAUDE.md")).unwrap();
    assert!(link.file_type().is_symlink());
    assert_eq!(
        fs::read_to_string(root.join("AGENTS.md")).unwrap(),
        "Two.\n"
    );
}

#[gpui_kit::test]
fn a_word_of_a_note_is_kept_nowhere_in_the_data_of_usta(cx: &mut TestAppContext) {
    const WORD: &str = "zanzibar-lighthouse";
    let (reader, cx) = reader(|_, _| {}, cx);
    let folder = reader.notes(reader.desk.folder.path());
    let note = write(&folder, "tea.md", &format!("---\nname: tea\n---\n{WORD}\n"));
    reader
        .desk
        .view
        .update(cx, |view, cx| view.look_at_knowledge(cx));
    frame(cx);
    reader.unfold(Fold::Memory, cx);
    reader.press("tea", cx);
    rewrite("zanzibar-lighthouse, twice", cx);
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "zanzibar-lighthouse, twice"
    );
    let mut folders = vec![reader.desk.home.path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let kept = fs::read(&path).unwrap_or_default();
            let kept = String::from_utf8_lossy(&kept).into_owned();
            assert!(!kept.contains(WORD), "{}", path.display());
        }
    }
    assert!(note.exists());
}

#[gpui_kit::test]
fn a_file_of_settings_that_is_not_json_is_not_written(cx: &mut TestAppContext) {
    let good = "{ \"hooks\": { \"Stop\": [{ \"hooks\": [{ \"command\": \"look.sh\" }] }] } }";
    let (reader, cx) = reader(
        |project, _| drop(write(project, ".claude/settings.json", good)),
        cx,
    );
    reader.unfold(Fold::Hooks, cx);
    reader.press("Stop", cx);
    cx.update(|window, cx| {
        window.click(ids::KNOWLEDGE_TEXT, cx);
        window.press("secondary-a", cx);
        window.input("{ \"hooks\": ", cx);
    });
    frame(cx);
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    assert_eq!(reader.desk.file(".claude/settings.json"), good);
    cx.update(|window, _| assert!(window.try_find(ids::KNOWLEDGE_NOTE).is_some()));
}

#[gpui_kit::test]
fn a_plugin_can_be_read_and_not_written(cx: &mut TestAppContext) {
    let (reader, cx) = reader(
        |_, home| {
            let plugin = home.join("cache/sketch");
            write(
                &plugin,
                "skills/draw/SKILL.md",
                "---\ndescription: Draws\n---\nbody\n",
            );
            let install = serde_json::json!([{ "scope": "user", "installPath": plugin }]);
            let list = serde_json::json!({ "version": 2, "plugins": { "sketch@shop": install } });
            write(
                home,
                ".claude/plugins/installed_plugins.json",
                &list.to_string(),
            );
        },
        cx,
    );
    reader.unfold(Fold::Skills, cx);
    let draw = reader.line("sketch:draw", cx);
    assert_eq!(draw.label.as_deref(), Some("plugin sketch"));
    assert_eq!(draw.removal, None);
    let ade_ui::project::knowledge::Act::Open(opens) = &draw.act else {
        panic!("a skill of a plugin opens");
    };
    assert_eq!(opens.owner, Owner::Plugin("sketch".to_owned()));
    reader.press("sketch:draw", cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::KNOWLEDGE_TEXT).is_some());
        assert!(window.try_find(ids::KNOWLEDGE_SAVE).is_none());
    });
    click(ids::KNOWLEDGE_BACK, cx);
    assert!(reader.line("sketch:draw", cx).is_inside);
}

#[gpui_kit::test]
fn a_note_claude_would_not_find_offers_its_line(cx: &mut TestAppContext) {
    let (reader, cx) = reader(|_, _| {}, cx);
    let folder = reader.notes(reader.desk.folder.path());
    write(
        &folder,
        "maria.md",
        "---\nname: maria\ndescription: Reviews on Fridays\n---\nShe does.\n",
    );
    let index = write(&folder, "MEMORY.md", "- [Tea](tea.md)\n");
    reader
        .desk
        .view
        .update(cx, |view, cx| view.look_at_knowledge(cx));
    frame(cx);
    reader.unfold(Fold::Memory, cx);
    reader.press("Add the line", cx);
    frame(cx);
    let kept = std::fs::read_to_string(&index).unwrap();
    assert_eq!(kept, "- [Tea](tea.md)\n", "nothing is written by a click");
    click(ids::KNOWLEDGE_SAVE, cx);
    frame(cx);
    let kept = std::fs::read_to_string(&index).unwrap();
    assert_eq!(
        kept.lines().collect::<Vec<_>>(),
        ["- [Tea](tea.md)", "- [maria](maria.md): Reviews on Fridays"]
    );
}

#[gpui_kit::test]
fn a_note_goes_to_the_trash_only_after_a_yes(cx: &mut TestAppContext) {
    let bin = TempDir::new().unwrap();
    cx.update(|cx| cx.set_global(Trash::Folder(bin.path().to_path_buf())));
    let (reader, cx) = reader(|_, _| {}, cx);
    let folder = reader.notes(reader.desk.folder.path());
    let note = write(
        &folder,
        "tests-first.md",
        "---\nname: tests-first\ntype: feedback\n---\nWrite it.\n",
    );
    let index = write(
        &folder,
        "MEMORY.md",
        "- [Tests](tests-first.md)\n- [Tea](tea.md)\n",
    );
    reader
        .desk
        .view
        .update(cx, |view, cx| view.look_at_knowledge(cx));
    frame(cx);
    reader.unfold(Fold::Memory, cx);
    let line = reader.line("tests-first", cx);
    assert_eq!(line.label.as_deref(), Some("how to work"));

    click(ids::knowledge_remove(&line.id), cx);
    cx.update(|window, cx| window.press("enter", cx));
    frame(cx);
    assert!(note.exists(), "Enter alone deletes nothing");

    let file = note.clone();
    reader.desk.view.update_in(cx, |view, window, cx| {
        view.confirm_forgetting(file, window, cx);
    });
    frame(cx);
    click(ids::QUESTION_ANSWER, cx);
    frame(cx);
    assert!(!note.exists());
    assert!(bin.path().join("tests-first.md").exists());
    assert_eq!(fs::read_to_string(index).unwrap(), "- [Tea](tea.md)\n");
}

#[gpui_kit::test]
fn a_remark_is_unfolded_and_hidden(cx: &mut TestAppContext) {
    let (reader, cx) = reader(
        |project, home| {
            write(project, "CLAUDE.md", "Always run `make fmt`.\n");
            write(home, ".claude/CLAUDE.md", "Never run `make fmt`.\n");
        },
        cx,
    );
    let quarrel = "These two rules disagree about `make fmt`";
    reader.press(quarrel, cx);
    let inside: Vec<String> = reader
        .lines(cx)
        .into_iter()
        .filter(|line| line.section == Section::WorthALook && line.is_inside)
        .map(|line| line.name)
        .collect();
    assert_eq!(
        inside,
        [
            "Never run `make fmt`.",
            "Always run `make fmt`.",
            "Do not show"
        ]
    );
    reader.press("Do not show", cx);
    frame(cx);
    assert!(!reader.lines(cx).iter().any(|line| line.name == quarrel));
}

#[gpui_kit::test]
fn a_rule_of_the_project_is_deleted_where_it_is_seen(cx: &mut TestAppContext) {
    let bin = TempDir::new().unwrap();
    cx.update(|cx| cx.set_global(Trash::Folder(bin.path().to_path_buf())));
    let (reader, cx) = reader(
        |project, _| {
            write(project, "CLAUDE.md", "Run the tests.\n");
            let rule = "Leave generated files alone.\n";
            write(project, ".claude/rules/generated.md", rule);
        },
        cx,
    );
    assert_eq!(reader.line("CLAUDE.md", cx).removal, None);
    let line = reader.line(".claude/rules/generated.md", cx);
    let file = reader.desk.folder.path().join(".claude/rules/generated.md");
    click(ids::knowledge_remove(&line.id), cx);
    assert!(file.exists(), "it asks first");
    click(ids::QUESTION_ANSWER, cx);
    frame(cx);
    assert!(!file.exists());
    assert!(bin.path().join("generated.md").exists());
}
