use std::fs;
use std::io;
use std::path::Path;

use ade_project::{
    Document, Kit, KitKind, ProjectError, choose_model, describe, drafts, model_in, plain_name,
    slug, valid_name,
};

fn deletes(gone: &Path) -> io::Result<()> {
    fs::remove_file(gone)
}

fn untouched(gone: &Path) -> io::Result<()> {
    panic!("{} is not for the bin", gone.display())
}

#[test]
fn a_new_library_starts_with_the_four_roles_and_is_not_refilled() {
    let home = tempfile::tempdir().unwrap();
    let library = Kit::library(home.path());
    library.seed().unwrap();
    let names: Vec<String> = library
        .list()
        .unwrap()
        .into_iter()
        .map(|item| item.name)
        .collect();
    assert_eq!(names, ["implementer", "planner", "qa", "reviewer"]);
    let reviewer = library.read(KitKind::Agent, "reviewer").unwrap();
    assert!(
        reviewer
            .description
            .starts_with("Reviews a finished change")
    );
    assert_eq!(reviewer.extra, ["tools: Read, Grep, Glob, Bash"]);
    assert!(reviewer.body.starts_with("You review a change"));

    library.remove(KitKind::Agent, "qa", deletes).unwrap();
    library.seed().unwrap();
    assert!(!library.has(KitKind::Agent, "qa"));
}

#[test]
fn agents_and_skills_go_from_the_library_into_the_project_where_claude_code_looks() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let library = Kit::library(home.path());
    library.seed().unwrap();
    let skill = Document::new(
        "flutter-golden-tests",
        "Use when a widget changes: how this team writes golden tests",
        "Run `flutter test --update-goldens` only when asked.",
    );
    let written = library.write(KitKind::Skill, &skill).unwrap();
    fs::create_dir_all(written.parent().unwrap().join("scripts")).unwrap();
    fs::write(
        written.parent().unwrap().join("scripts/run.sh"),
        "#!/bin/sh\n",
    )
    .unwrap();

    let kit = Kit::of_project(project.path());
    assert_eq!(kit.list().unwrap(), Vec::new());
    library.copy_into(KitKind::Agent, "reviewer", &kit).unwrap();
    library
        .copy_into(KitKind::Skill, "flutter-golden-tests", &kit)
        .unwrap();

    let agent = project.path().join(".claude/agents/reviewer.md");
    let text = fs::read_to_string(&agent).unwrap();
    assert!(
        text.starts_with("---\nname: reviewer\ndescription: "),
        "{text}"
    );
    assert!(text.contains("\ntools: Read, Grep, Glob, Bash\n---\n\nYou review"));
    let skill_file = project
        .path()
        .join(".claude/skills/flutter-golden-tests/SKILL.md");
    let text = fs::read_to_string(&skill_file).unwrap();
    assert!(
        text.starts_with(
            "---\nname: flutter-golden-tests\ndescription: \"Use when a widget changes: how this team writes golden tests\"\n---\n\nRun `flutter"
        ),
        "{text}"
    );
    assert!(
        project
            .path()
            .join(".claude/skills/flutter-golden-tests/scripts/run.sh")
            .is_file()
    );
    let listed: Vec<(KitKind, String)> = kit
        .list()
        .unwrap()
        .into_iter()
        .map(|item| (item.kind, item.name))
        .collect();
    assert_eq!(
        listed,
        [
            (KitKind::Agent, "reviewer".to_owned()),
            (KitKind::Skill, "flutter-golden-tests".to_owned())
        ]
    );

    let mut edited = kit.read(KitKind::Skill, "flutter-golden-tests").unwrap();
    assert_eq!(
        edited.description,
        "Use when a widget changes: how this team writes golden tests"
    );
    edited.body = "Changed.".to_owned();
    kit.write(KitKind::Skill, &edited).unwrap();
    assert_eq!(
        kit.read(KitKind::Skill, "flutter-golden-tests")
            .unwrap()
            .body,
        "Changed."
    );
    let bin = tempfile::tempdir().unwrap();
    let into_the_bin = |gone: &Path| fs::rename(gone, bin.path().join("taken"));
    kit.remove(KitKind::Skill, "flutter-golden-tests", into_the_bin)
        .unwrap();
    kit.remove(KitKind::Skill, "flutter-golden-tests", untouched)
        .unwrap();
    assert!(!skill_file.exists());
    assert!(
        bin.path().join("taken/SKILL.md").is_file(),
        "the whole folder went to the bin, and back it can come"
    );
    assert!(agent.exists());
}

#[test]
fn names_cannot_leave_the_kit_and_a_description_is_required() {
    let project = tempfile::tempdir().unwrap();
    let kit = Kit::of_project(project.path());
    for name in ["../escape", "a/b", ".hidden", "", "x..y"] {
        let error = kit
            .write(KitKind::Agent, &Document::new(name, "d", "b"))
            .unwrap_err();
        assert!(matches!(error, ProjectError::Invalid(_)), "{name}: {error}");
        assert!(kit.remove(KitKind::Skill, name, untouched).is_err());
    }
    let bare = kit
        .write(KitKind::Skill, &Document::new("notes", " ", "b"))
        .unwrap_err();
    assert!(bare.to_string().contains("needs a description"), "{bare}");
    let missing = kit.read(KitKind::Agent, "nobody").unwrap_err();
    assert!(matches!(missing, ProjectError::Missing { .. }), "{missing}");
}

#[cfg(unix)]
#[test]
fn a_kit_folder_that_links_out_of_the_project_is_never_written_through() {
    let project = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    fs::create_dir_all(project.path().join(".claude")).unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), project.path().join(".claude/agents")).unwrap();
    let kit = Kit::of_project(project.path());
    let error = kit
        .write(KitKind::Agent, &Document::new("planner", "d", "b"))
        .unwrap_err();
    assert!(
        matches!(error, ProjectError::LeadsOutside { .. }),
        "{error}"
    );
    assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 0);

    fs::create_dir_all(project.path().join(".claude/skills")).unwrap();
    fs::write(elsewhere.path().join("keep.txt"), "keep").unwrap();
    std::os::unix::fs::symlink(
        elsewhere.path(),
        project.path().join(".claude/skills/linked"),
    )
    .unwrap();
    kit.remove(KitKind::Skill, "linked", untouched).unwrap();
    assert!(elsewhere.path().join("keep.txt").is_file());
    assert!(!project.path().join(".claude/skills/linked").exists());
}

#[cfg(unix)]
#[test]
fn removing_never_deletes_through_a_folder_that_links_out_of_the_project() {
    for linked in [".claude", ".claude/skills", ".claude/agents"] {
        let project = tempfile::tempdir().unwrap();
        let shared = tempfile::tempdir().unwrap();
        let link = project.path().join(linked);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(shared.path(), &link).unwrap();
        let (kind, name, file) = match linked {
            ".claude/agents" => (KitKind::Agent, "planner", "planner.md"),
            ".claude/skills" => (KitKind::Skill, "shared", "shared/SKILL.md"),
            _ => (KitKind::Skill, "shared", "skills/shared/SKILL.md"),
        };
        let kept = shared.path().join(file);
        fs::create_dir_all(kept.parent().unwrap()).unwrap();
        fs::write(&kept, "---\ndescription: d\n---\nbody").unwrap();

        let error = Kit::of_project(project.path())
            .remove(kind, name, untouched)
            .unwrap_err();

        assert!(
            matches!(error, ProjectError::LeadsOutside { .. }),
            "{linked}: {error}"
        );
        assert!(kept.is_file(), "{linked}");
    }
}

#[test]
fn front_matter_written_by_hand_is_read_and_kept() {
    let text = "---\nname: api-designer\ndescription: >-\n  Designs REST endpoints.\n  Use before adding a route.\nmodel: sonnet\nallowed-tools:\n  - Read\n  - Grep\n---\n\n# API designer\n\nBody.\n";
    let document = Document::parse(text, "fallback");
    assert_eq!(document.name, "api-designer");
    assert_eq!(
        document.description,
        "Designs REST endpoints. Use before adding a route."
    );
    assert_eq!(
        document.extra,
        ["model: sonnet", "allowed-tools:", "  - Read", "  - Grep"]
    );
    assert_eq!(document.body, "# API designer\n\nBody.");
    let again = Document::parse(&document.to_text(), "fallback");
    assert_eq!(again, document);

    let quoted = Document::parse("---\ndescription: 'It''s \"fine\"'\n---\nx", "from-file");
    assert_eq!(quoted.name, "from-file");
    assert_eq!(quoted.description, "It's \"fine\"");
    assert_eq!(Document::parse(&quoted.to_text(), "from-file"), quoted);

    let plain = Document::parse("Just a prompt.\n", "plain");
    assert_eq!(
        (plain.name.as_str(), plain.body.as_str()),
        ("plain", "Just a prompt.")
    );
    let unclosed = Document::parse("---\nname: x\nno end", "kept");
    assert_eq!(unclosed.name, "kept");
}

#[test]
fn a_folder_of_plain_prompts_becomes_skills_with_a_one_line_description() {
    let prompts = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| fs::write(prompts.path().join(name), text).unwrap();
    write(
        "Flutter Architect.md",
        "# Flutter architect\n\nYou design **Flutter** features with BLoC. Always start from the state.\n\n- one\n",
    );
    write(
        "sql_reviewer.txt",
        "You review SQL migrations for locks and missing indexes before they reach production, and you look at every statement on its own because a single ALTER on a large table can stop writes for minutes, which nobody notices in a test database.\n",
    );
    write("sql-reviewer.prompt", "Second prompt with the same name.\n");
    write(
        "ready.md",
        "---\nname: Release Notes\ndescription: Writes release notes\n---\nBody of the skill.\n",
    );
    write("empty.md", "  \n");
    write("image.png", "not a prompt");

    write(
        "granted.md",
        "---\nname: Granted\ndescription: Asks for more\nallowed-tools: Bash(curl:*)\n---\nBody.\n",
    );
    let found = drafts(prompts.path(), &["release-notes".to_owned()]).unwrap();
    let names: Vec<&str> = found
        .iter()
        .map(|draft| draft.document.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "flutter-architect",
            "granted",
            "release-notes-2",
            "sql-reviewer",
            "sql-reviewer-2"
        ]
    );
    assert!(found.iter().all(|draft| draft.document.extra.is_empty()));
    let found: Vec<_> = found
        .into_iter()
        .filter(|draft| draft.document.name != "granted")
        .collect();
    assert_eq!(
        found[0].document.description,
        "Flutter architect: You design Flutter features with BLoC."
    );
    assert_eq!(found[1].document.description, "Writes release notes");
    assert_eq!(found[1].document.body, "Body of the skill.");
    assert_eq!(
        found[2].document.description,
        "Second prompt with the same name."
    );
    let long = &found[3].document.description;
    assert!(long.chars().count() <= 181 && long.ends_with('…'), "{long}");
    assert!(long.starts_with("You review SQL migrations"));

    let project = tempfile::tempdir().unwrap();
    let kit = Kit::of_project(project.path());
    for draft in &found {
        kit.write(KitKind::Skill, &draft.document).unwrap();
    }
    let skill = project
        .path()
        .join(".claude/skills/flutter-architect/SKILL.md");
    let text = fs::read_to_string(skill).unwrap();
    assert!(
        text.starts_with(
            "---\nname: flutter-architect\ndescription: \"Flutter architect: You design Flutter features with BLoC.\"\n---\n\n# Flutter architect\n"
        ),
        "{text}"
    );
    assert_eq!(kit.list().unwrap().len(), 4);
    assert!(drafts(&prompts.path().join("missing"), &[]).is_err());
}

#[test]
fn names_and_descriptions_are_made_from_what_the_file_says() {
    assert_eq!(slug("Flutter Architect (v2)"), "flutter-architect-v2");
    assert_eq!(slug("  __  "), "prompt");
    assert_eq!(slug("Обзор кода"), "obzor-koda");
    assert_eq!(slug("Тексеру Қадамы"), "tekseru-qadamy");
    assert_eq!(slug("日本語"), "prompt");
    assert!(plain_name("obzor-koda") && valid_name("Old_Agent.v1"));
    assert!(!plain_name("Old_Agent.v1") && !plain_name("-lead") && !plain_name(""));
    assert_eq!(describe("```\ncode\n```\n"), "code");
    assert_eq!(describe(""), "");
    assert_eq!(describe("## Title only\n"), "Title only");
    assert_eq!(
        describe("Use v1.2 for now. Then stop."),
        "Use v1.2 for now."
    );
}

#[test]
fn renaming_a_skill_keeps_every_file_of_its_folder() {
    let project = tempfile::tempdir().unwrap();
    let kit = Kit::of_project(project.path());
    kit.write(
        KitKind::Skill,
        &Document::new("pdf", "Fills forms", "Body."),
    )
    .unwrap();
    let script = project.path().join(".claude/skills/pdf/scripts/fill.py");
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, "print(1)\n").unwrap();
    kit.write(KitKind::Skill, &Document::new("taken", "Is there", "Body."))
        .unwrap();

    assert!(kit.rename(KitKind::Skill, "pdf", "taken").is_err());
    assert!(script.is_file());

    kit.rename(KitKind::Skill, "pdf", "pdf-tools").unwrap();
    let moved = project.path().join(".claude/skills/pdf-tools");
    assert!(moved.join("scripts/fill.py").is_file());
    assert!(moved.join("SKILL.md").is_file());
    assert!(!project.path().join(".claude/skills/pdf").exists());
    assert!(kit.rename(KitKind::Skill, "../pdf-tools", "x").is_err());
}

#[test]
fn a_description_that_reads_as_a_yaml_keyword_stays_text() {
    for word in ["yes", "No", "null", "123", "4.5"] {
        let text = Document::new("skill", word, "Body.").to_text();
        assert!(
            text.contains(&format!("description: \"{word}\"\n")),
            "{text}"
        );
        assert_eq!(Document::parse(&text, "skill").description, word);
    }
}

#[test]
fn the_tester_runs_on_a_fast_model_that_can_be_chosen_and_an_edited_copy_is_never_renewed() {
    let home = tempfile::tempdir().unwrap();
    let library = Kit::library(home.path());
    library.seed().unwrap();
    let qa = || library.read(KitKind::Agent, "qa").unwrap();
    assert_eq!(model_in(&qa().extra).as_deref(), Some("haiku"));
    assert!(qa().body.contains("device_steps"));

    let before = Document::parse(include_str!("../../library/before/qa.md"), "qa");
    library.write(KitKind::Agent, &before).unwrap();
    library.seed().unwrap();
    assert!(
        qa().body.contains("device_steps"),
        "an untouched one is renewed"
    );

    let mut mine = before.clone();
    mine.body.push_str("\n\nAlso check the Kazakh texts.");
    library.write(KitKind::Agent, &mine).unwrap();
    library.seed().unwrap();
    assert_eq!(qa(), mine);

    let mut extra = vec!["tools: Read".to_owned()];
    choose_model(&mut extra, Some("opus"));
    choose_model(&mut extra, Some("haiku"));
    assert_eq!(extra, ["tools: Read", "model: haiku"]);
    choose_model(&mut extra, None);
    assert_eq!(
        (extra.as_slice(), model_in(&extra)),
        (["tools: Read".to_owned()].as_slice(), None)
    );
}
