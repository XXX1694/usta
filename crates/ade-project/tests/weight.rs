#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use ade_project::{LoadedBy, context_parts};

fn write(root: &Path, name: &str, text: &str) {
    let file = root.join(name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

#[test]
fn what_every_session_of_a_project_starts_with_is_listed_with_its_weight() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    write(root, "CLAUDE.md", &"rule ".repeat(800));
    write(root, ".claude/rules/tests.md", "Run the tests.\n");
    let scoped = "---\npaths:\n  - \"src/**\"\n---\nOnly for these files.\n";
    write(root, ".claude/rules/deep/api.md", scoped);
    let agent = "---\nname: tester\ndescription: Tries the app out.\n---\n\nA long body.\n";
    write(root, ".claude/agents/tester.md", agent);
    let parts = context_parts(root, &[("instructions", &"word ".repeat(80))]);
    let told: Vec<(LoadedBy, &str)> = parts
        .iter()
        .map(|part| (part.by, part.name.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            (LoadedBy::Rules, "CLAUDE.md"),
            (LoadedBy::Usta, "instructions"),
            (LoadedBy::Agents, "tester"),
            (LoadedBy::Rules, ".claude/rules/tests.md"),
        ]
    );
    assert_eq!((parts[0].tokens, parts[1].tokens), (1_000, 100));
}

#[test]
fn an_empty_folder_weighs_nothing() {
    let folder = tempfile::tempdir().unwrap();
    assert!(context_parts(folder.path(), &[]).is_empty());
}
