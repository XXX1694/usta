use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ade_bridge::{BridgeError, Does, Health, Installer, Steps};

use crate::install::installer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    Folder,
    File(Vec<u8>),
    Link(PathBuf),
}

pub type Tree = BTreeMap<String, (Stands, u32)>;

pub fn tree(root: &Path) -> Tree {
    let mut found = Tree::new();
    walk(root, root, &mut found);
    found
}

fn walk(root: &Path, folder: &Path, found: &mut Tree) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.strip_prefix(root).unwrap().display().to_string();
        let seen = fs::symlink_metadata(&path).unwrap();
        let mode = seen.permissions().mode() & 0o777;
        if seen.file_type().is_symlink() {
            found.insert(name, (Stands::Link(fs::read_link(&path).unwrap()), mode));
        } else if seen.is_dir() {
            found.insert(name, (Stands::Folder, mode));
            walk(root, &path, found);
        } else {
            found.insert(name, (Stands::File(fs::read(&path).unwrap()), mode));
        }
    }
}

pub fn project_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = project.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    project
}

pub const SETTINGS: &str = ".claude/settings.local.json";
pub const EXCLUDE: &str = ".git/info/exclude";
const WITH_FOUR_SPACES: &str = "{\n    \"permissions\": {\n        \"allow\": [\"Bash(cargo test:*)\"]\n    },\n    \"hooks\": {\n        \"Stop\": [{ \"hooks\": [{ \"type\": \"command\", \"command\": \"say done\" }] }]\n    }\n}";
pub const ON_ONE_LINE: &str = r#"{"env":{"B":"2","A":"1"},"statusLine":{"type":"command","command":"~/.claude/line.sh"},"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"other-tool guard"}]}]}}"#;
const WITH_TABS_AND_WINDOWS_ENDS: &str =
    "{\r\n\t\"hooks\": {},\r\n\t\"enabledMcpjsonServers\": [ \"linear\" ]\r\n}\r\n";
const WITH_AN_EMPTY_GROUP: &str = "{ \"hooks\": { \"Stop\": [ { \"hooks\": [] } ] } }\n";

#[test]
fn what_stood_there_before_usta_stands_there_again_byte_for_byte() {
    type Link = Option<(&'static str, &'static str)>;
    let a_link = Some((SETTINGS, "../conf/local.json"));
    let whole: [(&[(&str, &str)], Link); 13] = [
        (&[("README.md", "a project\n")], None),
        (&[(".claude/settings.json", "{}\n")], None),
        (&[(SETTINGS, WITH_FOUR_SPACES)], None),
        (&[(SETTINGS, ON_ONE_LINE)], None),
        (&[(SETTINGS, WITH_TABS_AND_WINDOWS_ENDS)], None),
        (&[(SETTINGS, WITH_AN_EMPTY_GROUP)], None),
        (&[(SETTINGS, "")], None),
        (&[(SETTINGS, "  \n")], None),
        (&[(SETTINGS, "{}")], None),
        (
            &[(SETTINGS, WITH_FOUR_SPACES), (EXCLUDE, "# mine\n*.log")],
            None,
        ),
        (&[(EXCLUDE, "# mine\n")], None),
        (&[(".git/info/keep", ""), (SETTINGS, ON_ONE_LINE)], None),
        (
            &[("conf/local.json", ON_ONE_LINE), (".claude/keep", "")],
            a_link,
        ),
    ];
    for (files, link) in whole {
        let home = tempfile::tempdir().unwrap();
        let project = project_with(files);
        if let Some((link, leads_to)) = link {
            symlink(leads_to, project.path().join(link)).unwrap();
        }
        let before = tree(project.path());
        let installer = installer(home.path());

        let is_heard = installer.install(project.path()).is_ok();
        assert_eq!(is_heard, link.is_none(), "{files:?}");
        if is_heard {
            assert_eq!(installer.health(project.path()), Health::Installed);
            assert_ne!(tree(project.path()), before, "{files:?}");
            installer.install(project.path()).unwrap();
        }
        installer.remove(project.path()).unwrap();

        assert_eq!(tree(project.path()), before, "{files:?}");
        installer.remove(project.path()).unwrap();
        assert_eq!(tree(project.path()), before, "{files:?}");
    }
}

#[test]
fn a_file_nobody_may_write_keeps_its_bytes_and_its_rights() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, ON_ONE_LINE)]);
    let path = Installer::settings_path(project.path());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let before = tree(project.path());
    let installer = installer(home.path());

    installer.install(project.path()).unwrap();
    installer.remove(project.path()).unwrap();

    assert_eq!(tree(project.path()), before);
}

#[test]
fn a_folder_nobody_may_write_and_a_file_with_a_mistake_are_never_touched() {
    let home = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    let mistaken = project_with(&[(SETTINGS, "{ \"hooks\": [oops"), (EXCLUDE, "# mine\n")]);
    let before = tree(mistaken.path());
    assert!(installer.install(mistaken.path()).is_err());
    assert!(installer.remove(mistaken.path()).is_err());
    assert_eq!(tree(mistaken.path()), before);

    let closed = project_with(&[(SETTINGS, ON_ONE_LINE), (EXCLUDE, "# mine\n")]);
    let folder = closed.path().join(".claude");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let before = tree(closed.path());
    let failed = installer.install(closed.path());
    let after = tree(closed.path());
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(failed.is_err());
    assert_eq!(after, before);
}

#[test]
fn a_file_without_a_line_of_usta_is_left_as_it_is() {
    for theirs in ["{}", ON_ONE_LINE, WITH_AN_EMPTY_GROUP, "  \n"] {
        let home = tempfile::tempdir().unwrap();
        let project = project_with(&[(SETTINGS, theirs), (EXCLUDE, SETTINGS)]);
        let before = tree(project.path());

        installer(home.path()).remove(project.path()).unwrap();

        assert_eq!(tree(project.path()), before, "{theirs:?}");
    }
}

#[test]
fn what_the_person_changed_meanwhile_stays_and_only_the_lines_of_usta_go() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, ON_ONE_LINE), (EXCLUDE, "# mine\n")]);
    let path = Installer::settings_path(project.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let mut changed = crate::install::settings(project.path());
    changed["env"]["C"] = "3".into();
    fs::write(&path, changed.to_string()).unwrap();
    let exclude = project.path().join(EXCLUDE);
    let theirs = format!("{}dist/\n", fs::read_to_string(&exclude).unwrap());
    fs::write(&exclude, theirs).unwrap();

    installer.remove(project.path()).unwrap();

    let left = crate::install::settings(project.path());
    let mut wanted: serde_json::Value = serde_json::from_str(ON_ONE_LINE).unwrap();
    wanted["env"]["C"] = "3".into();
    assert_eq!(left, wanted);
    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\ndist/\n");
}

#[test]
fn a_file_wiped_and_written_again_is_still_taken_back_whole() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(EXCLUDE, "# mine")]);
    let before = tree(project.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    fs::remove_dir_all(project.path().join(".claude")).unwrap();
    installer.install(project.path()).unwrap();

    installer.remove(project.path()).unwrap();
    assert_eq!(tree(project.path()), before);

    fs::create_dir_all(project.path().join(".claude")).unwrap();
    fs::write(Installer::settings_path(project.path()), ON_ONE_LINE).unwrap();
    let theirs = tree(project.path());
    installer.install(project.path()).unwrap();
    installer.remove(project.path()).unwrap();
    assert_eq!(tree(project.path()), theirs);
}

pub fn with_a_copy(project: &Path, copy: &Path) {
    let linked = project.join(".git/worktrees/slot-1");
    fs::create_dir_all(&linked).unwrap();
    let its_git = format!("{}\n", copy.join(".git").display());
    fs::write(linked.join("gitdir"), its_git).unwrap();
    let back = format!("gitdir: {}\n", linked.display());
    fs::write(copy.join(".git"), back).unwrap();
}

#[test]
fn a_leave_takes_usta_out_of_the_copies_of_the_project_and_then_its_line() {
    let home = tempfile::tempdir().unwrap();
    let copy = project_with(&[]);
    let project = project_with(&[(EXCLUDE, "# mine\n")]);
    with_a_copy(project.path(), copy.path());
    let (before, of_the_copy) = (tree(project.path()), tree(copy.path()));
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    installer.install(copy.path()).unwrap();

    let steps = installer.would_remove(project.path()).unwrap();
    let told: Vec<_> = steps.told().into_iter().map(|step| step.path).collect();
    let in_the_copy = Installer::settings_path(copy.path());
    assert!(
        told.contains(&in_the_copy),
        "the copy is told too: {told:?}"
    );
    assert!(!steps.keeps_the_line_in_git());
    steps.are_done().unwrap();
    assert_eq!(tree(copy.path()), of_the_copy, "the copy is as it was");
    assert_eq!(tree(project.path()), before, "and so is the project");
    assert_eq!(installer.would_remove(project.path()).unwrap().told(), []);
}

#[test]
fn the_line_in_git_stays_while_a_copy_keeps_a_settings_file_of_the_person() {
    let home = tempfile::tempdir().unwrap();
    let theirs = "{ \"model\": \"opus\" }";
    let copy = project_with(&[(SETTINGS, theirs)]);
    let project = project_with(&[(EXCLUDE, "# mine\n")]);
    with_a_copy(project.path(), copy.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    installer.install(copy.path()).unwrap();
    let exclude = project.path().join(EXCLUDE);
    let in_the_copy = Installer::settings_path(copy.path());

    let steps = installer.would_remove(project.path()).unwrap();
    assert!(steps.keeps_its_own_line_in_git(), "said before the leave");
    steps.are_done().unwrap();
    assert_eq!(fs::read_to_string(&in_the_copy).unwrap(), theirs);
    assert_eq!(
        fs::read_to_string(&exclude).unwrap(),
        "# mine\n.claude/settings.local.json\n",
        "the copy would show the file of the person to git"
    );
    assert!(!Installer::settings_path(project.path()).exists());

    fs::remove_file(&in_the_copy).unwrap();
    let steps = installer.would_remove(project.path()).unwrap();
    assert_eq!(steps.told().len(), 1, "only the line is left to take");
    steps.are_done().unwrap();
    assert_eq!(fs::read_to_string(&exclude).unwrap(), "# mine\n");
}

fn changed(before: &Tree, after: &Tree) -> BTreeMap<String, &'static str> {
    let names = before.keys().chain(after.keys());
    let differing = names.filter_map(|name| {
        let how = match (before.get(name), after.get(name)) {
            (None, Some(_)) => "made",
            (Some(_), None) => "removed",
            (was, is) if was != is => "changed",
            _ => return None,
        };
        Some((name.clone(), how))
    });
    differing.collect()
}

fn told(root: &Path, steps: &Steps) -> BTreeMap<String, &'static str> {
    let named = steps.told().into_iter().map(|step| {
        let name = step.path.strip_prefix(root).unwrap().display().to_string();
        let how = match step.does {
            Does::Makes => "made",
            Does::Changes | Does::Trims | Does::GivesBack => "changed",
            Does::Removes => "removed",
        };
        (name, how)
    });
    named.collect()
}

#[test]
fn what_is_told_before_is_what_is_done_and_nothing_else() {
    let whole: [&[(&str, &str)]; 9] = [
        &[("README.md", "a project\n")],
        &[(".claude/settings.json", "{}\n"), (EXCLUDE, "")],
        &[(SETTINGS, WITH_FOUR_SPACES), (EXCLUDE, "# mine\n*.log")],
        &[(SETTINGS, ON_ONE_LINE), (".git/info/keep", "")],
        &[(SETTINGS, WITH_TABS_AND_WINDOWS_ENDS), (EXCLUDE, SETTINGS)],
        &[
            (SETTINGS, WITH_AN_EMPTY_GROUP),
            (".gitignore", ".claude/\n"),
        ],
        &[(SETTINGS, ""), (".git/info/keep", "")],
        &[(SETTINGS, "{}")],
        &[(SETTINGS, "{ \"hooks\": [oops"), (EXCLUDE, "# mine\n")],
    ];
    for files in whole {
        let home = tempfile::tempdir().unwrap();
        let project = project_with(files);
        let installer = installer(home.path());
        let plans: [&dyn Fn() -> Result<Steps, BridgeError>; 4] = [
            &|| installer.would_install(project.path()),
            &|| installer.would_install(project.path()),
            &|| installer.would_remove(project.path()),
            &|| installer.would_remove(project.path()),
        ];
        for (turn, plan) in plans.into_iter().enumerate() {
            let before = tree(project.path());
            let Ok(steps) = plan() else {
                assert_eq!(tree(project.path()), before, "{files:?}");
                continue;
            };
            let said = told(project.path(), &steps);
            assert_eq!(tree(project.path()), before, "a look changes nothing");

            steps.are_done().unwrap();

            let done = changed(&before, &tree(project.path()));
            assert_eq!(said, done, "{files:?}, turn {turn}");
            assert_eq!(said.is_empty(), turn % 2 == 1, "{files:?}, turn {turn}");
        }
    }
}

#[test]
fn a_file_is_said_to_come_back_only_when_it_comes_back_whole() {
    let home = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    let whole = project_with(&[(SETTINGS, ON_ONE_LINE)]);
    let touched = project_with(&[(SETTINGS, ON_ONE_LINE)]);
    let unknown = project_with(&[(SETTINGS, ON_ONE_LINE)]);
    let made = project_with(&[]);
    for project in [&whole, &touched, &made] {
        installer.install(project.path()).unwrap();
    }
    let mut theirs = crate::install::settings(touched.path());
    theirs["env"]["C"] = "3".into();
    fs::write(Installer::settings_path(touched.path()), theirs.to_string()).unwrap();
    super::install::installer(tempfile::tempdir().unwrap().path())
        .install(unknown.path())
        .unwrap();

    let does = |project: &tempfile::TempDir| {
        let steps = installer.would_remove(project.path()).unwrap();
        let does = steps.does_to(&Installer::settings_path(project.path()));
        steps.are_done().unwrap();
        does
    };
    assert_eq!(does(&whole), Some(Does::GivesBack));
    assert_eq!(
        fs::read_to_string(Installer::settings_path(whole.path())).unwrap(),
        ON_ONE_LINE
    );
    assert_eq!(does(&touched), Some(Does::Trims));
    assert_eq!(does(&unknown), Some(Does::Trims));
    assert_eq!(does(&made), Some(Does::Removes));
    assert_eq!(does(&made), None);
}

#[test]
fn what_stood_there_is_kept_where_only_the_person_reads_it() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, r#"{"env":{"TOKEN":"secret"}}"#)]);
    installer(home.path()).install(project.path()).unwrap();

    let shelf = home.path().join("bridge/before");
    let kept: Vec<_> = fs::read_dir(&shelf).unwrap().flatten().collect();
    assert_eq!(kept.len(), 1);
    let rights = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(rights(&shelf), 0o700);
    assert_eq!(rights(&kept[0].path()), 0o600);
    assert_eq!(
        tree(project.path()).len(),
        2,
        "nothing of it lies in the project"
    );

    installer(home.path()).remove(project.path()).unwrap();
    assert_eq!(fs::read_dir(&shelf).unwrap().count(), 0);
}
