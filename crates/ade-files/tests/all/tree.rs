use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use ade_files::index::Files;
use ade_files::tree::{
    BadName, Entry, NotMade, check_name, count_files, create_file, create_folder, into_the_bin,
    out_of_the_bin, read_folder, rename,
};
use tempfile::TempDir;

fn project(files: &[(&str, &str)]) -> TempDir {
    let room = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = room.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    room
}

fn shown(entries: &[Entry]) -> Vec<String> {
    let told = entries.iter().map(|entry| {
        let end = if entry.is_folder { "/" } else { "" };
        let mark = if entry.is_ignored { "~" } else { "" };
        format!("{mark}{}{end}", entry.name)
    });
    told.collect()
}

#[test]
fn a_folder_is_read_in_order_and_knows_what_git_ignores() {
    let room = project(&[
        (".gitignore", "build\n*.log\n!keep.log\n/only_here\n"),
        (".git/info/exclude", "mine.txt\n"),
        (".git/HEAD", ""),
        ("lib/.gitignore", "made.dart\n"),
        ("lib/made.dart", ""),
        ("lib/only_here", ""),
        ("lib/file10.dart", ""),
        ("lib/file2.dart", ""),
        ("build/app/out.txt", ""),
        ("a.log", ""),
        ("keep.log", ""),
        ("mine.txt", ""),
        ("only_here", ""),
        (".env", ""),
        (".DS_Store", ""),
    ]);
    let root = room.path();
    let top = read_folder(root, root).unwrap();
    assert_eq!(
        shown(&top),
        [
            "~build/",
            "lib/",
            ".env",
            ".gitignore",
            "~a.log",
            "keep.log",
            "~mine.txt",
            "~only_here"
        ]
    );
    let lib = read_folder(root, &root.join("lib")).unwrap();
    let wanted = [
        ".gitignore",
        "file2.dart",
        "file10.dart",
        "~made.dart",
        "only_here",
    ];
    assert_eq!(shown(&lib), wanted);
    let deep = read_folder(root, &root.join("build/app")).unwrap();
    assert_eq!(shown(&deep), ["~out.txt"], "its folder is ignored");
}

#[test]
fn folders_with_one_folder_inside_stand_in_one_line() {
    let room = project(&[
        ("src/main/java/App.java", ""),
        ("src/main/java/Cart.java", ""),
        ("lib/split/split.dart", ""),
        ("lib/main.dart", ""),
    ]);
    let top = read_folder(room.path(), room.path()).unwrap();
    assert_eq!(shown(&top), ["lib/", "src/main/java/"]);
    assert_eq!(*top[1].path, *room.path().join("src/main/java"));
}

#[test]
fn a_link_says_where_it_leads_and_a_closed_folder_says_no() {
    let room = project(&[("lib/a.dart", ""), ("shut/b.dart", "")]);
    let root = room.path();
    symlink("lib", root.join("same")).unwrap();
    symlink("nowhere", root.join("lost")).unwrap();
    let top = read_folder(root, root).unwrap();
    let told = |name: &str| top.iter().find(|entry| *entry.name == *name).unwrap();
    assert!(told("same").is_folder && !told("lost").is_folder);
    assert_eq!(told("same").leads_to.as_deref(), Some(Path::new("lib")));
    let shut = root.join("shut");
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(read_folder(root, &shut).is_err());
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_new_file_brings_its_folders_and_takes_nobodys_place() {
    let room = project(&[("lib/a.dart", "here")]);
    let lib = room.path().join("lib");
    let made = create_file(&lib, "split/new.dart").unwrap();
    assert_eq!(made, lib.join("split/new.dart"));
    assert_eq!(fs::read(&made).unwrap(), b"");
    assert!(create_folder(&lib, "deep/er").unwrap().is_dir());
    for name in ["a.dart", "split"] {
        let taken = create_file(&lib, name);
        assert!(matches!(taken, Err(NotMade::Taken)), "{name}: {taken:?}");
    }
    assert_eq!(fs::read(lib.join("a.dart")).unwrap(), b"here");
    for (name, wanted) in [
        ("", BadName::Empty),
        ("  ", BadName::Empty),
        ("new/", BadName::EndsWithASlash),
        ("../out.dart", BadName::LeadsAway),
        ("/etc/new", BadName::LeadsAway),
        ("a\0b", BadName::LeadsAway),
    ] {
        assert_eq!(check_name(name), Err(wanted), "{name:?}");
        let made = create_file(&lib, name);
        assert!(matches!(made, Err(NotMade::BadName(why)) if why == wanted));
    }
    assert_eq!(check_name(&"x".repeat(256)), Err(BadName::TooLong));
    assert!(!room.path().join("out.dart").exists());
}

#[test]
fn a_name_is_changed_also_in_its_case_and_over_nobody() {
    let room = project(&[("Split.dart", "text"), ("other.dart", "other")]);
    let (from, to) = (
        room.path().join("Split.dart"),
        room.path().join("split.dart"),
    );
    rename(&from, &to).unwrap();
    let names: Vec<String> = read_folder(room.path(), room.path())
        .unwrap()
        .into_iter()
        .map(|entry| entry.name.to_string())
        .collect();
    assert_eq!(names, ["other.dart", "split.dart"]);
    let over = rename(&to, &room.path().join("other.dart"));
    assert!(matches!(over, Err(NotMade::Taken)), "{over:?}");
    assert_eq!(fs::read(room.path().join("other.dart")).unwrap(), b"other");
    let gone = rename(&room.path().join("no.dart"), &room.path().join("yes.dart"));
    assert!(matches!(gone, Err(NotMade::Gone)), "{gone:?}");
}

#[test]
fn what_went_into_the_bin_comes_back_with_its_rights() {
    let room = project(&[("lib/run.sh", "echo"), ("lib/deep/a.dart", "a")]);
    let script = room.path().join("lib/run.sh");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o750)).unwrap();
    let binned = into_the_bin(&script).unwrap();
    assert!(!script.exists());
    out_of_the_bin(&binned).unwrap();
    assert_eq!(fs::read(&script).unwrap(), b"echo");
    let mode = fs::metadata(&script).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o750);
    let folder = into_the_bin(&room.path().join("lib")).unwrap();
    assert!(!room.path().join("lib").exists());
    out_of_the_bin(&folder).unwrap();
    assert_eq!(count_files(room.path(), 100), 2);
    let again = out_of_the_bin(&folder);
    assert!(matches!(again, Err(NotMade::Gone)), "{again:?}");
}

#[test]
fn the_list_of_files_leaves_out_what_git_ignores() {
    let room = project(&[
        (".gitignore", "build\n"),
        (".git/HEAD", ""),
        (".github/check.yml", ""),
        ("build/out.txt", ""),
        ("lib/a.dart", ""),
        ("main.dart", ""),
    ]);
    let files = Files::under(room.path());
    let wanted = [".github/check.yml", ".gitignore", "lib/a.dart", "main.dart"];
    assert_eq!(files.paths, wanted);
    let all = Files::with_ignored(room.path());
    assert_eq!(all.paths.len(), 5);
    assert!(all.paths.contains(&"build/out.txt".to_owned()));
}
