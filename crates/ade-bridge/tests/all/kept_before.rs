use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::time::{Duration, SystemTime};

use ade_bridge::Installer;

use crate::install::installer;
use crate::taken_back::{EXCLUDE, ON_ONE_LINE, SETTINGS, project_with, tree};

type Files = &'static [(&'static str, &'static str)];

const THEIRS: &str = "{ \"model\": \"opus\",\n\t\"env\": {\"TOKEN\": \"secret-of-the-person\"} }";

fn allow(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn kept(home: &Path) -> usize {
    let shelf = fs::read_dir(home.join("bridge/before"));
    shelf.map_or(0, |records| records.count())
}

fn with_a_copy(project: &Path, copy: &Path) {
    let linked = project.join(".git/worktrees/slot-1");
    fs::create_dir_all(&linked).unwrap();
    let its_git = format!("{}\n", copy.join(".git").display());
    fs::write(linked.join("gitdir"), its_git).unwrap();
}

#[test]
fn a_leave_that_failed_is_tried_again_and_the_file_still_comes_back() {
    for (theirs, has_a_copy) in [(THEIRS, true), ("{}", true), (THEIRS, false), ("{}", false)] {
        let home = tempfile::tempdir().unwrap();
        let copy = project_with(&[(".git", "gitdir: elsewhere\n")]);
        let project = project_with(&[(EXCLUDE, "# mine\n"), (SETTINGS, theirs)]);
        let installer = installer(home.path());
        let before = tree(project.path());
        installer.install(project.path()).unwrap();
        if has_a_copy {
            with_a_copy(project.path(), copy.path());
            installer.install(copy.path()).unwrap();
        }
        let folder = project.path().join(".claude");

        allow(&folder, 0o555);
        let failed = installer.remove(project.path());
        allow(&folder, 0o755);
        assert!(failed.is_err(), "{theirs:?}, a copy: {has_a_copy}");

        installer.remove(project.path()).unwrap();
        let after = tree(project.path());
        assert_eq!(
            after.get(SETTINGS),
            before.get(SETTINGS),
            "{theirs:?}, a copy: {has_a_copy}"
        );
        assert_eq!(after.get(EXCLUDE), before.get(EXCLUDE));
        assert!(!Installer::settings_path(copy.path()).exists());
    }
}

#[test]
fn an_install_that_failed_keeps_no_word_about_the_project() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[("README.md", "a project\n")]);
    let installer = installer(home.path());

    allow(project.path(), 0o555);
    let failed = installer.install(project.path());
    allow(project.path(), 0o755);
    assert!(failed.is_err());
    assert_eq!(kept(home.path()), 0);

    fs::create_dir(project.path().join(".claude")).unwrap();
    let theirs = tree(project.path());
    installer.remove(project.path()).unwrap();
    assert_eq!(
        tree(project.path()),
        theirs,
        "the folder is the person's own"
    );
}

#[test]
fn usta_writes_nothing_into_a_project_whose_earlier_state_it_cannot_keep() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(EXCLUDE, "# mine\n"), (SETTINGS, "{}")]);
    let installer = installer(home.path());
    let shelf = home.path().join("bridge/before");
    fs::create_dir_all(shelf.parent().unwrap()).unwrap();
    fs::write(&shelf, "not a folder").unwrap();
    let theirs = tree(project.path());

    let failed = installer.install(project.path()).unwrap_err().to_string();
    assert!(failed.contains("could not be kept aside"), "{failed}");
    assert_eq!(tree(project.path()), theirs, "nothing was written");

    fs::remove_file(&shelf).unwrap();
    installer.install(project.path()).unwrap();
    installer.remove(project.path()).unwrap();
    assert_eq!(tree(project.path()), theirs, "the empty file is theirs");
}

#[test]
fn what_stood_in_a_folder_that_is_long_gone_is_not_kept_for_ever() {
    let (home, room) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let month = Duration::from_secs(30 * 24 * 60 * 60);
    let folders = ["stays", "moved", "came-back"].map(|name| room.path().join(name));
    let installer = installer(home.path());
    for folder in &folders {
        fs::create_dir_all(folder.join(".claude")).unwrap();
        fs::write(folder.join(SETTINGS), THEIRS).unwrap();
        installer.install(folder).unwrap();
    }
    assert_eq!(kept(home.path()), 3);
    for gone in &folders[1..] {
        fs::remove_dir_all(gone).unwrap();
    }

    let soon = SystemTime::now() + month - Duration::from_secs(60);
    assert_eq!(installer.forgets_folders_long_gone(soon), 0);
    fs::create_dir_all(&folders[2]).unwrap();
    let later = SystemTime::now() + month + Duration::from_secs(60);
    assert_eq!(installer.forgets_folders_long_gone(later), 1);
    assert_eq!(
        kept(home.path()),
        2,
        "a folder that is there keeps its record"
    );
}

#[test]
fn a_folder_usta_made_stays_when_the_person_put_something_into_it() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[("README.md", "a project\n")]);
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    fs::write(project.path().join(".claude/notes.md"), "mine\n").unwrap();

    installer.remove(project.path()).unwrap();

    let left: Vec<String> = tree(project.path()).into_keys().collect();
    assert_eq!(left, [".claude", ".claude/notes.md", "README.md"]);
}

#[test]
fn a_line_in_git_that_cannot_be_read_now_is_taken_back_later() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(EXCLUDE, "# mine\n"), (SETTINGS, THEIRS)]);
    let before = tree(project.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let exclude = project.path().join(EXCLUDE);

    allow(&exclude, 0o000);
    installer.remove(project.path()).unwrap();
    allow(&exclude, 0o644);
    let settings = fs::read_to_string(Installer::settings_path(project.path()));
    assert_eq!(settings.unwrap(), THEIRS);
    assert_eq!(kept(home.path()), 1, "the line is still known as Usta's");

    installer.remove(project.path()).unwrap();
    assert_eq!(tree(project.path()), before);
    assert_eq!(kept(home.path()), 0);
}

#[test]
fn the_steps_never_print_what_the_settings_hold() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, THEIRS)]);
    let installer = installer(home.path());

    let comes = format!("{:?}", installer.would_install(project.path()).unwrap());
    installer.install(project.path()).unwrap();
    let goes = format!("{:?}", installer.would_remove(project.path()).unwrap());

    assert!(
        comes.contains("Text of") && goes.contains("Text of"),
        "{goes}"
    );
    assert!(!comes.contains("secret-of-the-person"), "{comes}");
    assert!(!goes.contains("secret-of-the-person"), "{goes}");
}

#[test]
fn a_line_in_git_that_stays_is_known_before_the_leave() {
    let (home, earlier) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let known = project_with(&[(SETTINGS, THEIRS), (EXCLUDE, "# mine\n")]);
    let from_before = project_with(&[(SETTINGS, THEIRS), (EXCLUDE, "# mine\n")]);
    let without_git = project_with(&[(SETTINGS, THEIRS)]);
    let installer = installer(home.path());
    crate::install::installer(earlier.path())
        .install(from_before.path())
        .unwrap();
    for project in [&known, &from_before, &without_git] {
        installer.install(project.path()).unwrap();
    }

    let stays = |project: &tempfile::TempDir| {
        let steps = installer.would_remove(project.path()).unwrap();
        let stays = steps.keeps_the_line_in_git();
        steps.are_done().unwrap();
        let line = fs::read_to_string(project.path().join(EXCLUDE)).unwrap_or_default();
        assert_eq!(
            line.contains(SETTINGS),
            stays,
            "what is said is what is there"
        );
        stays
    };
    assert!(!stays(&known));
    assert!(stays(&from_before), "nobody knows whose line it is");
    assert!(!stays(&without_git));
}

#[test]
fn a_link_of_the_person_stays_a_link_and_usta_writes_through_none() {
    let linked: [(Files, &str, &str, bool); 4] = [
        (
            &[("conf/local.json", ON_ONE_LINE), (".claude/keep", "")],
            SETTINGS,
            "../conf/local.json",
            false,
        ),
        (&[(".claude/keep", "")], SETTINGS, "../nowhere.json", false),
        (
            &[("conf/exclude", "# mine\n"), (".git/info/keep", "")],
            EXCLUDE,
            "../../conf/exclude",
            true,
        ),
        (&[(".git/info/keep", "")], EXCLUDE, "../../nowhere", true),
    ];
    for (files, link, leads_to, is_heard) in linked {
        let home = tempfile::tempdir().unwrap();
        let project = project_with(files);
        symlink(leads_to, project.path().join(link)).unwrap();
        let before = tree(project.path());
        let installer = installer(home.path());

        assert_eq!(
            installer.install(project.path()).is_ok(),
            is_heard,
            "{link}"
        );
        let with_usta = tree(project.path());
        assert_eq!(
            with_usta.get(link),
            before.get(link),
            "{link} -> {leads_to}"
        );
        assert_eq!(
            with_usta.get("conf/local.json"),
            before.get("conf/local.json")
        );
        assert_eq!(with_usta.get("conf/exclude"), before.get("conf/exclude"));
        assert_eq!(with_usta == before, !is_heard, "{link}");

        installer.remove(project.path()).unwrap();
        assert_eq!(tree(project.path()), before, "{link} -> {leads_to}");
    }
}

#[test]
fn a_file_the_person_turned_into_a_link_later_is_left_to_the_person() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, THEIRS), (EXCLUDE, "# mine\n")]);
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    for (file, kept, leads_to) in [
        (SETTINGS, "conf/local.json", "../conf/local.json"),
        (EXCLUDE, "conf/exclude", "../../conf/exclude"),
    ] {
        let (file, kept) = (project.path().join(file), project.path().join(kept));
        fs::create_dir_all(kept.parent().unwrap()).unwrap();
        fs::rename(&file, &kept).unwrap();
        symlink(leads_to, &file).unwrap();
    }
    let linked = tree(project.path());

    assert!(installer.would_remove(project.path()).is_err());
    assert!(installer.remove(project.path()).is_err());
    assert_eq!(tree(project.path()), linked);

    let settings = project.path().join(SETTINGS);
    fs::remove_file(&settings).unwrap();
    fs::rename(project.path().join("conf/local.json"), &settings).unwrap();
    let steps = installer.would_remove(project.path()).unwrap();
    assert!(
        steps.keeps_the_line_in_git(),
        "a link is not written through"
    );
    steps.are_done().unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(tree(project.path()).get(EXCLUDE), linked.get(EXCLUDE));
    assert_eq!(kept(home.path()), 1, "the line is still known as Usta's");
}

#[test]
fn a_line_of_usta_that_stays_is_said_also_when_the_file_is_clean_already() {
    let home = tempfile::tempdir().unwrap();
    let copy = project_with(&[(".git", "gitdir: elsewhere\n"), (SETTINGS, THEIRS)]);
    let project = project_with(&[(EXCLUDE, "# mine\n"), (SETTINGS, THEIRS)]);
    let own = project_with(&[(EXCLUDE, "# mine\n.claude/settings.local.json\n")]);
    let installer = installer(home.path());
    with_a_copy(project.path(), copy.path());
    for folder in [&project, &copy] {
        installer.install(folder.path()).unwrap();
    }

    installer.remove(project.path()).unwrap();
    let again = installer.would_remove(project.path()).unwrap();
    assert_eq!(again.told(), [], "both files are the person's own again");
    assert!(again.keeps_its_own_line_in_git(), "the copy still needs it");

    let theirs = installer.would_remove(own.path()).unwrap();
    assert!(theirs.keeps_the_line_in_git() && !theirs.keeps_its_own_line_in_git());
}
