use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::knowledge::{Memory, NoteKind, Places, forget, memory};
use serde_json::json;

use super::home::Home;

fn folder_of(home: &Home) -> PathBuf {
    memory(&home.places).folder
}

fn with_notes() -> (Home, PathBuf) {
    let home = Home::new();
    let folder = folder_of(&home);
    fs::create_dir_all(&folder).unwrap();
    let note = |name: &str, kind: &str, body: &str| {
        let head = format!("name: {name}\ndescription: About {name}\nmetadata:\n  type: {kind}");
        fs::write(
            folder.join(format!("{name}.md")),
            format!("---\n{head}\n---\n\n{body}\n"),
        )
        .unwrap();
    };
    note(
        "tests-first",
        "feedback",
        "Write the test.\n\nThen the code.\nThen rest.\nFourth.",
    );
    note("maria", "user", "Likes tea, see [[tests-first]].");
    note("alone", "project", "Nobody names me.");
    let index = "# Memory\n- [Tests first](tests-first.md) before code\n- [Maria](maria.md)\n- [Gone](gone.md)\n";
    fs::write(folder.join("MEMORY.md"), index).unwrap();
    (home, folder)
}

fn told<'a>(memory: &'a Memory, name: &str) -> &'a ade_project::knowledge::Note {
    memory.notes.iter().find(|note| note.name == name).unwrap()
}

#[test]
fn notes_are_told_with_their_kind_and_whether_claude_finds_them() {
    let (home, _) = with_notes();
    let memory = memory(&home.places);
    assert!(memory.is_on);
    let first = told(&memory, "tests-first");
    assert_eq!(first.kind, Some(NoteKind::HowToWork));
    assert_eq!(first.about, "About tests-first");
    assert_eq!(
        first.begins,
        ["Write the test.", "Then the code.", "Then rest."]
    );
    assert!(first.is_in_the_index);
    assert_eq!(memory.line_for(first), None);
    let alone = told(&memory, "alone");
    assert!(!alone.is_in_the_index);
    assert_eq!(
        memory.line_for(alone).as_deref(),
        Some("- [alone](alone.md): About alone")
    );
    let lost: Vec<(usize, &str)> = memory
        .lost
        .iter()
        .map(|lost| (lost.line, lost.name.as_str()))
        .collect();
    assert_eq!(lost, [(4, "gone.md")]);
    assert_eq!(memory.pointing_to(first), ["maria"]);
}

#[test]
fn the_end_of_a_long_index_is_not_read() {
    let (home, folder) = with_notes();
    fs::write(folder.join("MEMORY.md"), "- a line\n".repeat(230)).unwrap();
    assert_eq!(memory(&home.places).left_out, 30);
    fs::write(
        folder.join("MEMORY.md"),
        format!("{}\n", "a".repeat(9_999)).repeat(3),
    )
    .unwrap();
    assert_eq!(memory(&home.places).left_out, 1);
}

#[test]
fn a_note_goes_with_its_line_and_a_fall_between_the_two_leaves_no_line_to_nowhere() {
    let (home, folder) = with_notes();
    let file = folder.join("tests-first.md");
    let index = || fs::read_to_string(folder.join("MEMORY.md")).unwrap();
    let fallen = forget(&folder, &file, |_| Err(io::Error::other("no bin")));
    assert!(fallen.is_err());
    assert!(!index().contains("tests-first"));
    assert!(file.exists());
    assert!(!told(&memory(&home.places), "tests-first").is_in_the_index);

    let bin = home.places.home.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let throw = |file: &Path| fs::rename(file, bin.join(file.file_name().unwrap()));
    forget(&folder, &file, throw).unwrap();
    assert!(!file.exists() && bin.join("tests-first.md").exists());
    assert_eq!(
        index(),
        "# Memory\n- [Maria](maria.md)\n- [Gone](gone.md)\n"
    );

    let outside = home.write("harbor/CLAUDE.md", "rules\n");
    assert!(forget(&folder, &outside, |_| Ok(())).is_err());
    assert!(outside.exists());
}

#[test]
fn a_neighbour_on_the_same_line_stays_and_a_linked_index_stays_a_link() {
    let (home, folder) = with_notes();
    let shared = home.write(
        "shared/index.md",
        "- [Tests](tests-first.md), [Maria](maria.md)\n",
    );
    let index = folder.join("MEMORY.md");
    fs::remove_file(&index).unwrap();
    std::os::unix::fs::symlink(&shared, &index).unwrap();
    let gone = |file: &Path| fs::remove_file(file);
    forget(&folder, &folder.join("tests-first.md"), gone).unwrap();
    assert!(fs::symlink_metadata(&index).unwrap().is_symlink());
    assert_eq!(
        fs::read_to_string(&shared).unwrap(),
        "- [Maria](maria.md)\n"
    );

    fs::write(&shared, "- [Maria](maria.md), then [Alone](alone.md)\n").unwrap();
    forget(&folder, &folder.join("alone.md"), gone).unwrap();
    assert_eq!(
        fs::read_to_string(&shared).unwrap(),
        "- [Maria](maria.md), then\n"
    );
    assert!(told(&memory(&home.places), "maria").is_in_the_index);
}

#[test]
fn what_is_said_about_a_note_goes_with_it_and_a_site_beside_it_stays() {
    let (_home, folder) = with_notes();
    let index = folder.join("MEMORY.md");
    let left = |line: &str| {
        fs::write(&index, line).unwrap();
        forget(&folder, &folder.join("tests-first.md"), |_| Ok(())).unwrap();
        fs::read_to_string(&index).unwrap()
    };
    let maria = "- [Maria](maria.md) — пьёт чай\n";
    for line in [
        "- [Tests](tests-first.md) — до кода, [Maria](maria.md) — пьёт чай\n",
        "- [Maria](maria.md) — пьёт чай, [Tests](tests-first.md) — до кода\n",
        "- [[1] Tests](tests-first.md) before code; [Maria](maria.md) — пьёт чай\n",
    ] {
        assert_eq!(left(line), maria, "{line}");
    }
    let site = "- [Tests](tests-first.md), [the book](https://example.com/tests)\n";
    assert_eq!(left(site), "- [the book](https://example.com/tests)\n");
    assert_eq!(left("- [Tests](tests-first.md) before code\n"), "");
}

#[test]
fn a_copy_of_the_project_has_the_memory_of_the_project() {
    let home = Home::new();
    let folder = folder_of(&home);
    let link = format!(
        "gitdir: {}/.git/worktrees/blue\n",
        home.places.root.display()
    );
    let git = home.write("copies/blue/.git", &link);
    let copy = home.seen_from(git.parent().unwrap());
    assert_eq!(folder_of(&copy), folder);
}

#[test]
fn another_folder_is_taken_from_the_settings_and_from_a_project_only_when_it_is_trusted() {
    let home = Home::new();
    let usual = folder_of(&home);
    let chosen = |folder: &str| json!({ "autoMemoryDirectory": folder });
    home.write_json(
        "harbor/.claude/settings.json",
        chosen("~/notes-of-the-project"),
    );
    assert_eq!(folder_of(&home), usual);
    let trusted = json!({ "hasTrustDialogAccepted": true });
    let folder = home.places.folder.to_string_lossy().into_owned();
    home.write_json(".claude.json", json!({ "projects": { folder: trusted } }));
    let inside = |name: &str| home.places.home.join(name);
    assert_eq!(folder_of(&home), inside("notes-of-the-project"));

    let mine = Home::new();
    mine.write_json(".claude/settings.json", chosen("~/notes"));
    assert_eq!(folder_of(&mine), mine.places.home.join("notes"));

    let off = json!({ "autoMemoryEnabled": false });
    mine.write_json("harbor/.claude/settings.local.json", off);
    assert!(!memory(&mine.places).is_on);
    let elsewhere = Places {
        named: Some("harbor-notes".to_owned()),
        ..Home::new().places
    };
    assert!(
        memory(&elsewhere)
            .folder
            .ends_with("projects/harbor-notes/memory")
    );
}
