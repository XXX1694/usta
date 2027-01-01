use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ade_bridge::{Does, Health, Installer};

use crate::copies::{copy_of, repository, room};
use crate::install::installer;
use crate::taken_back::{EXCLUDE, ON_ONE_LINE, SETTINGS, project_with, tree};

const FROM_AN_EARLIER_USTA: &str = "# mine\n.claude/settings.local.json\ndist/\n";

#[test]
fn a_file_that_may_only_be_read_is_never_written_into() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, ON_ONE_LINE), (EXCLUDE, "# mine\n")]);
    let path = Installer::settings_path(project.path());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let before = tree(project.path());
    let installer = installer(home.path());

    let refused = installer.install(project.path()).unwrap_err().to_string();
    assert!(refused.contains("it may only be read"), "{refused}");
    assert_eq!(installer.health(project.path()), Health::Missing);
    assert!(!installer.would_take_something(project.path()));
    installer.remove(project.path()).unwrap();

    assert_eq!(tree(project.path()), before);
}

#[test]
fn lines_of_usta_in_a_file_that_was_closed_later_are_kept_true_and_taken_out() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, ON_ONE_LINE)]);
    let path = Installer::settings_path(project.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let of_an_older = fs::read_to_string(&path).unwrap().replace("Stop", "Halt");
    fs::write(&path, of_an_older).unwrap();
    let only_to_be_read = fs::Permissions::from_mode(0o444);
    fs::set_permissions(&path, only_to_be_read.clone()).unwrap();
    assert_eq!(installer.health(project.path()), Health::Outdated);

    installer.install(project.path()).unwrap();
    assert_eq!(installer.health(project.path()), Health::Installed);
    installer.remove(project.path()).unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), ON_ONE_LINE);
    let kept = fs::metadata(&path).unwrap().permissions();
    assert_eq!(kept.mode() & 0o777, only_to_be_read.mode());
}

#[test]
fn a_line_nobody_noted_goes_only_when_the_person_says_so() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(EXCLUDE, FROM_AN_EARLIER_USTA)]);
    let (root, exclude) = (project.path(), project.path().join(EXCLUDE));
    let installer = installer(home.path());
    installer.install(root).unwrap();

    let steps = installer.would_remove(root).unwrap();
    assert!(steps.keeps_the_line_in_git() && steps.keeps_an_unmarked_line_in_git());
    assert!(!steps.keeps_its_own_line_in_git());
    installer.remove(root).unwrap();
    let left = fs::read_to_string(&exclude).unwrap();
    assert_eq!(left, FROM_AN_EARLIER_USTA, "nobody said a word about it");

    let told = installer.clone().also_takes_unmarked_lines();
    installer.install(root).unwrap();
    let steps = told.would_remove(root).unwrap();
    assert_eq!(steps.does_to(&exclude), Some(Does::Changes));
    assert!(!steps.keeps_the_line_in_git() && !steps.keeps_an_unmarked_line_in_git());
    steps.are_done().unwrap();
    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\ndist/\n");
}

#[test]
fn a_line_in_a_project_usta_never_wrote_into_is_not_its_to_take() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(EXCLUDE, FROM_AN_EARLIER_USTA)]);
    let told = installer(home.path()).also_takes_unmarked_lines();
    let steps = told.would_remove(project.path()).unwrap();
    assert!(!steps.keeps_an_unmarked_line_in_git(), "nobody is asked");
    steps.are_done().unwrap();
    let left = fs::read_to_string(project.path().join(EXCLUDE)).unwrap();
    assert_eq!(left, FROM_AN_EARLIER_USTA);
}

#[test]
fn a_line_usta_noted_is_not_asked_about() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(EXCLUDE, "# mine\n")]);
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let steps = installer.would_remove(project.path()).unwrap();
    assert!(!steps.keeps_an_unmarked_line_in_git());
}

fn settings_in(folder: &Path, text: &str) {
    fs::create_dir_all(folder.join(".claude")).unwrap();
    fs::write(folder.join(SETTINGS), text).unwrap();
}

#[test]
fn a_line_a_worktree_needs_stays_also_when_the_person_would_let_it_go() {
    let (_room, at) = room();
    let (home, project, copy) = (at.join("home"), at.join("shop"), at.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "other");
    let exclude = project.join(EXCLUDE);
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, FROM_AN_EARLIER_USTA).unwrap();
    settings_in(&copy, "{ \"model\": \"opus\" }");
    let told = installer(&home).also_takes_unmarked_lines();
    told.install(&project).unwrap();

    let steps = told.would_remove(&project).unwrap();
    assert!(!steps.keeps_an_unmarked_line_in_git(), "there is no choice");
    steps.are_done().unwrap();
    let left = fs::read_to_string(&exclude).unwrap();
    assert_eq!(left, FROM_AN_EARLIER_USTA);
}
