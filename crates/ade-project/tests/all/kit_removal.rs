use std::fs;

use ade_project::{Kit, KitKind, ProjectError};

use crate::kit::untouched;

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
