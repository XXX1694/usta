#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ade_project::{Kit, KitKind, ProjectError};

const TEXT: &str = "---\ndescription: Writes the notes of a release\n---\nbody\n";

struct Places {
    _yard: tempfile::TempDir,
    project: PathBuf,
    shared: PathBuf,
}

fn places() -> Places {
    let yard = tempfile::tempdir().unwrap();
    let project = yard.path().join("project");
    let shared = yard.path().join("shared");
    fs::create_dir_all(project.join("tools")).unwrap();
    fs::create_dir_all(&shared).unwrap();
    Places {
        _yard: yard,
        project,
        shared,
    }
}

fn write(file: &Path) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, TEXT).unwrap();
}

fn link(from: &Path, to: &Path) {
    fs::create_dir_all(from.parent().unwrap()).unwrap();
    symlink(to, from).unwrap();
}

fn refuses(places: &Places, kind: KitKind, kept: &Path) {
    let answer = Kit::of_project(&places.project).remove(kind, "notes");
    assert!(kept.is_file(), "it was deleted outside the project");
    assert!(
        matches!(answer, Err(ProjectError::LeadsOutside { .. })),
        "{answer:?}"
    );
}

#[test]
fn a_shared_folder_of_skills_keeps_its_skills() {
    let places = places();
    let kept = places.shared.join("notes/SKILL.md");
    write(&kept);
    link(&places.project.join(".claude/skills"), &places.shared);
    refuses(&places, KitKind::Skill, &kept);
}

#[test]
fn a_shared_folder_of_agents_keeps_its_agents() {
    let places = places();
    let kept = places.shared.join("notes.md");
    write(&kept);
    link(&places.project.join(".claude/agents"), &places.shared);
    refuses(&places, KitKind::Agent, &kept);
}

#[test]
fn a_shared_claude_folder_keeps_its_skills() {
    let places = places();
    let kept = places.shared.join("skills/notes/SKILL.md");
    write(&kept);
    link(&places.project.join(".claude"), &places.shared);
    refuses(&places, KitKind::Skill, &kept);
}

#[test]
fn a_shared_claude_folder_keeps_its_agents() {
    let places = places();
    let kept = places.shared.join("agents/notes.md");
    write(&kept);
    link(&places.project.join(".claude"), &places.shared);
    refuses(&places, KitKind::Agent, &kept);
}

#[test]
fn a_link_inside_that_leads_to_a_link_outside_is_seen() {
    let places = places();
    let kept = places.shared.join("notes/SKILL.md");
    write(&kept);
    let between = places.project.join("tools/skills");
    link(&between, &places.shared);
    link(&places.project.join(".claude/skills"), &between);
    refuses(&places, KitKind::Skill, &kept);
}

#[test]
fn a_skill_that_is_a_link_loses_the_link_only() {
    let places = places();
    let kept = places.shared.join("notes/SKILL.md");
    write(&kept);
    let skill = places.project.join(".claude/skills/notes");
    link(&skill, &places.shared.join("notes"));
    let kit = Kit::of_project(&places.project);
    kit.remove(KitKind::Skill, "notes").unwrap();
    assert!(fs::symlink_metadata(&skill).is_err());
    assert_eq!(fs::read_to_string(&kept).unwrap(), TEXT);
}

#[test]
fn an_agent_that_is_a_link_loses_the_link_only() {
    let places = places();
    let kept = places.shared.join("notes.md");
    write(&kept);
    let agent = places.project.join(".claude/agents/notes.md");
    link(&agent, &kept);
    let kit = Kit::of_project(&places.project);
    kit.remove(KitKind::Agent, "notes").unwrap();
    assert!(fs::symlink_metadata(&agent).is_err());
    assert_eq!(fs::read_to_string(&kept).unwrap(), TEXT);
}

#[test]
fn a_link_that_stays_inside_is_as_good_as_a_folder() {
    let places = places();
    let own = places.project.join("tools/skills");
    write(&own.join("notes/SKILL.md"));
    link(&places.project.join(".claude/skills"), &own);
    let kit = Kit::of_project(&places.project);
    kit.remove(KitKind::Skill, "notes").unwrap();
    assert!(own.is_dir() && !own.join("notes").exists());
}

#[test]
fn what_is_there_goes_and_what_is_not_there_is_no_error() {
    let places = places();
    let kit = Kit::of_project(&places.project);
    write(&places.project.join(".claude/skills/notes/SKILL.md"));
    write(&places.project.join(".claude/agents/notes.md"));
    for kind in KitKind::ALL {
        kit.remove(kind, "notes").unwrap();
        assert!(!kit.has(kind, "notes"));
        kit.remove(kind, "notes").unwrap();
    }
}
