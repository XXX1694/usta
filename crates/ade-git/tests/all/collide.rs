use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_git::{ChangeKind, FileStatus, Held, Trial, snapshot};

use crate::support::{Repo, git, lines, replace_line, write};

const THEME: &str = "lib/theme.dart";

fn shop() -> Repo {
    let repo = Repo::new();
    repo.write(THEME, &lines(60));
    repo.write("lib/cart.dart", &lines(20));
    repo.write("pubspec.lock", &lines(30));
    repo.commit_all("shop");
    repo
}

fn read(root: &Path) -> String {
    fs::read_to_string(root.join(THEME)).unwrap()
}

fn edits(root: &Path, number: usize, words: &str) {
    write(
        root,
        THEME,
        replace_line(&read(root), number, words).as_bytes(),
    );
}

fn commits(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "--quiet", "-m", message]);
}

fn held(root: &Path, since: Option<&str>) -> Held {
    let files = snapshot(root).unwrap().files;
    Held::of(root, &files, since).unwrap().unwrap()
}

fn met(one: &Path, other: &Path) -> Vec<(String, u32)> {
    let Some(trial) = Trial::of(&held(one, None), &held(other, None)) else {
        return Vec::new();
    };
    let met = trial.run().unwrap();
    met.into_iter().map(|met| (met.path, met.places)).collect()
}

fn found(path: &str, places: u32) -> Vec<(String, u32)> {
    vec![(path.to_owned(), places)]
}

fn pair(repo: &Repo) -> (PathBuf, PathBuf) {
    let one = repo.worktree("slot-1", "task/pay");
    let other = repo.worktree("slot-2", "task/profile");
    (one, other)
}

#[test]
fn two_copies_that_change_the_same_lines_will_collide_there() {
    let repo = shop();
    let (one, other) = pair(&repo);
    assert_eq!(met(&one, &other), []);
    edits(&one, 5, "pay");
    edits(&one, 40, "pay again");
    assert_eq!(met(&one, &other), [], "only one of them changed it");
    edits(&other, 5, "profile");
    edits(&other, 40, "profile again");
    assert_eq!(met(&one, &other), found(THEME, 2));
    commits(&one, "pay");
    assert_eq!(
        met(&one, &other),
        found(THEME, 2),
        "a commit changes nothing"
    );
    commits(&other, "profile");
    assert_eq!(met(&other, &one), found(THEME, 2));
}

#[test]
fn other_places_of_one_file_are_told_and_do_not_collide() {
    let repo = shop();
    let (one, other) = pair(&repo);
    edits(&one, 5, "pay");
    edits(&other, 50, "profile");
    assert_eq!(met(&one, &other), found(THEME, 0));
    edits(&other, 5, "pay");
    edits(&other, 50, "line 50");
    assert_eq!(met(&one, &other), [], "both wrote the same");
}

#[test]
fn it_is_over_when_one_of_them_takes_the_change_back() {
    let repo = shop();
    let (one, other) = pair(&repo);
    edits(&one, 5, "pay");
    edits(&other, 5, "profile");
    assert_eq!(met(&one, &other), found(THEME, 1));
    git(&other, &["checkout", "--quiet", "--", THEME]);
    assert_eq!(met(&one, &other), []);
}

#[test]
fn a_lock_is_told_only_when_it_collides() {
    let repo = shop();
    let (one, other) = pair(&repo);
    let lock = |root: &Path, number: usize, words: &str| {
        let text = replace_line(&lines(30), number, words);
        write(root, "pubspec.lock", text.as_bytes());
    };
    lock(&one, 3, "pay");
    lock(&other, 25, "profile");
    assert_eq!(met(&one, &other), []);
    lock(&other, 3, "profile");
    edits(&one, 5, "pay");
    edits(&other, 5, "profile");
    let both = [found(THEME, 1), found("pubspec.lock", 1)].concat();
    assert_eq!(met(&one, &other), both, "what a tool writes comes last");
}

#[test]
fn what_the_project_calls_generated_is_quiet_too() {
    let repo = shop();
    repo.write(".gitattributes", "lib/theme.dart linguist-generated\n");
    repo.commit_all("attributes");
    let (one, other) = pair(&repo);
    edits(&one, 5, "pay");
    edits(&other, 50, "profile");
    assert_eq!(met(&one, &other), []);
    edits(&other, 5, "profile");
    assert_eq!(met(&one, &other), found(THEME, 1));
}

#[test]
fn nobody_is_blamed_for_what_came_from_the_trunk() {
    let repo = shop();
    let one = repo.worktree("slot-1", "task/pay");
    edits(&one, 5, "pay");
    edits(&repo.root, 5, "somebody else");
    repo.commit_all("on the trunk");
    let other = repo.worktree("slot-2", "task/profile");
    write(&other, "lib/cart.dart", b"profile\n");
    assert_eq!(met(&one, &other), [], "it changed another file");
    edits(&other, 50, "profile");
    assert_eq!(met(&one, &other), found(THEME, 0));
    edits(&one, 50, "pay");
    assert_eq!(met(&one, &other), found(THEME, 1), "only its own place");
}

#[test]
fn a_branch_that_was_squashed_into_the_trunk_meets_nobody_there() {
    let repo = shop();
    let one = repo.worktree("slot-1", "task/pay");
    edits(&one, 5, "pay");
    commits(&one, "pay");
    git(&repo.root, &["merge", "--quiet", "--squash", "task/pay"]);
    git(&repo.root, &["commit", "--quiet", "-m", "pay, squashed"]);
    let other = repo.worktree("slot-2", "task/profile");
    edits(&other, 5, "profile");
    assert_eq!(met(&one, &other), [], "the trunk has it all");
    assert_eq!(met(&other, &one), []);
    edits(&one, 40, "pay again");
    assert_eq!(
        met(&one, &other),
        found(THEME, 0),
        "only what is new counts"
    );
    edits(&other, 40, "profile again");
    assert_eq!(met(&one, &other), found(THEME, 1));
}

#[test]
fn a_squash_made_by_the_session_on_the_trunk_is_no_collision() {
    let repo = shop();
    let began = git(&repo.root, &["rev-parse", "HEAD"]);
    let one = repo.worktree("slot-1", "task/pay");
    edits(&one, 5, "pay");
    commits(&one, "pay");
    git(&repo.root, &["merge", "--quiet", "--squash", "task/pay"]);
    git(&repo.root, &["commit", "--quiet", "-m", "pay, squashed"]);
    edits(&repo.root, 5, "on the trunk");
    let run = |one: &Held, other: &Held| Trial::of(one, other).unwrap().run().unwrap();
    let trunk = held(&repo.root, Some(&began));
    assert_eq!(run(&held(&one, None), &trunk), []);
    assert_eq!(run(&trunk, &held(&one, None)), []);
    edits(&one, 5, "pay once more");
    let met = run(&held(&one, None), &trunk);
    assert_eq!((met.len(), met[0].places), (1, 1));
}

#[test]
fn work_on_the_trunk_counts_from_where_the_session_began() {
    let repo = shop();
    let began = git(&repo.root, &["rev-parse", "--short=7", "HEAD"]);
    let one = repo.worktree("slot-1", "task/pay");
    edits(&one, 5, "pay");
    edits(&repo.root, 5, "on the trunk");
    repo.commit_all("on the trunk");
    let pay = held(&one, None);
    assert!(Trial::of(&pay, &held(&repo.root, None)).is_none());
    let trial = Trial::of(&pay, &held(&repo.root, Some(&began))).unwrap();
    let places: Vec<u32> = trial.run().unwrap().iter().map(|met| met.places).collect();
    assert_eq!(places, [1]);
}

#[test]
fn a_file_that_moved_is_followed_and_one_that_went_collides_whole() {
    let repo = shop();
    let (one, other) = pair(&repo);
    fs::rename(one.join(THEME), one.join("lib/look.dart")).unwrap();
    edits(&other, 5, "profile");
    let told = met(&one, &other);
    assert!(told.iter().all(|(_, places)| *places == 0), "{told:?}");
    fs::remove_file(one.join("lib/look.dart")).unwrap();
    assert_eq!(met(&one, &other), found(THEME, 1));
}

#[test]
fn a_picture_collides_whole() {
    let repo = shop();
    repo.write("logo.png", "\0one");
    repo.commit_all("logo");
    let (one, other) = pair(&repo);
    write(&one, "logo.png", b"\0pay");
    write(&other, "logo.png", b"\0profile");
    assert_eq!(met(&one, &other), found("logo.png", 1));
}

#[test]
fn two_new_files_of_one_name_collide() {
    let repo = shop();
    let (one, other) = pair(&repo);
    let name = "lib/имя с пробелом.dart";
    write(&one, name, b"pay\n");
    write(&other, name, b"profile\n");
    assert_eq!(met(&one, &other), found(name, 1));
}

#[test]
fn one_folder_and_strange_repositories_are_no_pair() {
    let (repo, strange) = (shop(), shop());
    edits(&repo.root, 5, "pay");
    edits(&strange.root, 5, "profile");
    let mine = held(&repo.root, None);
    assert!(Trial::of(&mine, &mine).is_none());
    assert!(Trial::of(&mine, &held(&strange.root, None)).is_none());
}

fn everything_in(folder: &Path) -> Vec<(PathBuf, u64)> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        match path.is_dir() {
            true => all.extend(everything_in(&path)),
            false => all.push((path.clone(), fs::metadata(&path).unwrap().len())),
        }
    }
    all.sort();
    all
}

#[test]
fn a_trial_leaves_nothing_in_the_repository_and_runs_no_hook() {
    let repo = shop();
    let (one, other) = pair(&repo);
    let ran = repo.base.join("ran");
    repo.hook("post-index-change", &format!("touch '{}'", ran.display()));
    edits(&one, 5, "pay");
    edits(&other, 5, "profile");
    git(&other, &["add", THEME]);
    let _ = fs::remove_file(&ran);
    let (mine, theirs) = (held(&one, None), held(&other, None));
    let before = everything_in(&repo.base);
    let trial = Trial::of(&mine, &theirs).unwrap();
    assert_eq!(trial.run().unwrap().len(), 1);
    assert_eq!(everything_in(&repo.base), before);
    assert!(!ran.exists());
}

fn a_large_repository(files: usize) -> Repo {
    let repo = Repo::empty();
    let theme = lines(60);
    let mut told = format!("blob\nmark :1\ndata {}\n{theme}\n", theme.len());
    told.push_str("commit refs/heads/main\nmark :2\n");
    told.push_str("committer Usta <usta@example.invalid> 1800000000 +0000\ndata 5\nlarge\n");
    for at in 0..files {
        let folder = at % 500;
        told.push_str(&format!("M 100644 :1 src/{folder}/{at}.dart\n"));
    }
    told.push_str(&format!("M 100644 :1 {THEME}\n\n"));
    let script = repo.base.join("import");
    fs::write(&script, told).unwrap();
    let import = format!("git fast-import --quiet < '{}'", script.display());
    let ran = std::process::Command::new("/bin/sh")
        .args(["-c", &import])
        .current_dir(&repo.root)
        .status()
        .unwrap();
    assert!(ran.success());
    repo
}

#[test]
fn six_copies_of_fifty_thousand_files_are_compared_in_time() {
    let repo = a_large_repository(50_000);
    let copies: Vec<PathBuf> = (1..=6)
        .map(|at| {
            let path = repo.base.join(format!("slot-{at}"));
            let (place, branch) = (path.to_str().unwrap(), format!("task/{at}"));
            let add = ["worktree", "add", "--quiet", "--no-checkout", "-b"];
            repo.git(&[&add[..], &[branch.as_str(), place]].concat());
            let text = replace_line(&lines(60), 5, &format!("copy {at}"));
            write(&path, THEME, text.as_bytes());
            path.canonicalize().unwrap()
        })
        .collect();
    let changed = [FileStatus {
        path: THEME.to_owned(),
        old_path: None,
        staged: None,
        unstaged: Some(ChangeKind::Modified),
    }];
    let begun = Instant::now();
    let held: Vec<Held> = copies
        .iter()
        .map(|root| Held::of(root, &changed, None).unwrap().unwrap())
        .collect();
    let mut found = 0;
    for (at, one) in held.iter().enumerate() {
        for other in &held[at + 1..] {
            let met = Trial::of(one, other).unwrap().run().unwrap();
            found += met.iter().filter(|met| met.collides()).count();
        }
    }
    let took = begun.elapsed();
    assert_eq!(found, 15);
    println!("six copies, fifteen pairs: {took:?}");
    assert!(took < Duration::from_secs(20), "{took:?}");
}
