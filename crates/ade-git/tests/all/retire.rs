use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_git::{Checkpoints, CommitId, Holders, Keepsake, Pool, Retired, Slot, StaysFor, Wanted};

use crate::support::{self, Repo};

pub const LOSER: &str = "session-a";
const TOO_LARGE: u64 = 40 * 1024 * 1024;

pub struct Lost {
    pub repo: Repo,
    pub pool: Pool,
    pub slot: Slot,
    pub base: String,
}

impl Lost {
    pub fn after(work: impl Fn(&Path)) -> Self {
        let repo = Repo::new();
        repo.write(".gitignore", "*.db\ntarget/\n");
        repo.write("shared.txt", "base\n");
        repo.write("goes.txt", "goes\n");
        repo.commit_all("project");
        let base = repo.git(&["rev-parse", "HEAD"]);
        let pool = Pool::new(&repo.root, &repo.base.join("slots"), 12).unwrap();
        let wanted = [Wanted {
            holder: LOSER.to_owned(),
            branch: "task/a".to_owned(),
        }];
        let start = CommitId::parse(&base).unwrap();
        let mut taken = pool.acquire_together(&wanted, &start, &[]).unwrap();
        let slot = taken.remove(0);
        work(&slot.path);
        Self {
            repo,
            pool,
            slot,
            base,
        }
    }

    pub fn is_kept(&self) -> Keepsake {
        let kept = self.pool.keeps_for_long(LOSER, &self.base).unwrap();
        kept.expect("it has a copy")
    }

    pub fn retires(&self, kept: &Keepsake) -> Retired {
        self.pool
            .retire(self.slot.index, LOSER, kept, |_| {})
            .unwrap()
    }

    pub fn brings_back(&self, kept: &Keepsake) -> PathBuf {
        let back = self.pool.brings_back(LOSER, kept, &self.base, &[]);
        back.unwrap().1
    }

    pub fn stays_for(&self, kept: &Keepsake, why: StaysFor) {
        assert_eq!(self.retires(kept), Retired::Stays(why));
        assert!(self.slot.path.is_dir(), "the folder is there");
    }

    fn comes_back(&self, kept: &Keepsake) -> PathBuf {
        let into = self.repo.base.join("again");
        let branch = kept.branch.as_deref().unwrap();
        let add = ["worktree", "add", "--quiet", into.to_str().unwrap(), branch];
        self.repo.git(&add);
        Checkpoints::bring_back(&self.repo.root, (LOSER, &kept.point), &into).unwrap();
        into
    }
}

fn read_in(folder: &Path, file: &str) -> String {
    fs::read_to_string(folder.join(file)).unwrap()
}

pub fn everything_in(root: &Path) -> BTreeMap<String, (u32, Vec<u8>)> {
    let mut found = BTreeMap::new();
    let mut open = vec![root.to_path_buf()];
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap();
            let name = name.to_string_lossy().into_owned();
            let about = fs::symlink_metadata(&path).unwrap();
            if name == ".git" {
                continue;
            }
            if about.is_dir() {
                open.push(path);
                continue;
            }
            let bytes = match about.is_symlink() {
                true => fs::read_link(&path)
                    .unwrap()
                    .into_os_string()
                    .into_encoded_bytes(),
                false => fs::read(&path).unwrap(),
            };
            found.insert(name, (about.permissions().mode() & 0o777, bytes));
        }
    }
    found
}

pub fn an_hour_of_work(copy: &Path) {
    support::write(copy, "shared.txt", b"changed\n");
    support::write(copy, "new/имя с пробелом.txt", b"brand new\n");
    support::write(copy, "bytes.bin", &[0, 159, 146, 150]);
    support::write(copy, "run.sh", b"#!/bin/sh\n");
    let runs = fs::Permissions::from_mode(0o755);
    fs::set_permissions(copy.join("run.sh"), runs).unwrap();
    symlink("shared.txt", copy.join("link")).unwrap();
    fs::remove_file(copy.join("goes.txt")).unwrap();
}

#[test]
fn an_untouched_copy_leaves_and_its_work_comes_back_byte_for_byte() {
    let lost = Lost::after(an_hour_of_work);
    let before = everything_in(&lost.slot.path);
    let kept = lost.is_kept();
    assert_eq!(kept.branch.as_deref(), Some("task/a"));
    support::write(&lost.slot.path, "target/build.o", b"built");
    assert_eq!(lost.retires(&kept), Retired::Left);
    assert!(!lost.slot.path.exists());
    assert_ne!(lost.repo.git(&["branch", "--list", "task/a"]), "");
    let again = lost.comes_back(&kept);
    assert_eq!(everything_in(&again), before);
    let clean = lost.repo.git(&["status", "--porcelain"]);
    assert_eq!(clean, "", "the project itself is not touched");
}

#[test]
fn commits_of_its_own_stay_on_its_branch() {
    let lost = Lost::after(|copy| {
        support::write(copy, "shared.txt", b"committed\n");
        support::git(copy, &["commit", "--quiet", "-am", "own work"]);
        support::write(copy, "shared.txt", b"and more\n");
    });
    let kept = lost.is_kept();
    let head = kept.head.clone().unwrap();
    assert_ne!(head, lost.base);
    assert_eq!(lost.retires(&kept), Retired::Left);
    assert_eq!(lost.repo.git(&["rev-parse", "task/a"]), head);
    let again = lost.comes_back(&kept);
    let now = fs::read_to_string(again.join("shared.txt")).unwrap();
    assert_eq!(now, "and more\n");
}

#[test]
fn an_ignored_file_of_its_own_holds_the_copy_and_is_named() {
    let lost = Lost::after(|copy| {
        support::write(copy, "shared.txt", b"changed\n");
        support::write(copy, "notes.db", b"only here\n");
    });
    let kept = lost.is_kept();
    lost.stays_for(&kept, StaysFor::OwnFiles(vec!["notes.db".to_owned()]));
}

#[test]
fn a_file_too_large_to_keep_holds_the_copy_and_is_named() {
    let lost = Lost::after(|copy| {
        let film = File::create(copy.join("notes.mov")).unwrap();
        film.set_len(TOO_LARGE).unwrap();
    });
    let kept = lost.is_kept();
    lost.stays_for(&kept, StaysFor::NotSaved("notes.mov".to_owned()));
}

#[test]
fn a_repository_inside_holds_the_copy() {
    let lost = Lost::after(|copy| {
        let inner = copy.join("vendor");
        fs::create_dir(&inner).unwrap();
        support::git(&inner, &["init", "--quiet"]);
        support::write(&inner, "own.txt", b"own\n");
        support::git(&inner, &["add", "-A"]);
        support::git(&inner, &["commit", "--quiet", "-m", "inner"]);
    });
    let kept = lost.is_kept();
    lost.stays_for(&kept, StaysFor::NotSaved("vendor/".to_owned()));
}

#[test]
fn what_was_changed_after_the_choice_holds_the_copy() {
    let lost = Lost::after(|copy| support::write(copy, "shared.txt", b"changed\n"));
    let kept = lost.is_kept();
    support::write(&lost.slot.path, "shared.txt", b"changed again\n");
    lost.stays_for(&kept, StaysFor::Changed);
    support::write(&lost.slot.path, "shared.txt", b"changed\n");
    support::git(&lost.slot.path, &["commit", "--quiet", "-am", "by hand"]);
    lost.stays_for(&kept, StaysFor::Changed);
}

#[test]
fn commits_that_no_branch_holds_keep_the_copy() {
    let lost = Lost::after(|copy| {
        support::git(copy, &["switch", "--quiet", "--detach"]);
        support::write(copy, "shared.txt", b"loose\n");
        support::git(copy, &["commit", "--quiet", "-am", "loose"]);
    });
    let kept = lost.is_kept();
    lost.stays_for(&kept, StaysFor::LooseCommits);
}

#[cfg(target_os = "macos")]
#[test]
fn a_program_that_stands_in_the_copy_puts_it_off() {
    let lost = Lost::after(|copy| support::write(copy, "shared.txt", b"changed\n"));
    let kept = lost.is_kept();
    let mut stands = std::process::Command::new("/bin/sleep")
        .arg("60")
        .current_dir(&lost.slot.path)
        .spawn()
        .unwrap();
    let seen = lost.pool.retire(lost.slot.index, LOSER, &kept, |_| {});
    stands.kill().unwrap();
    stands.wait().unwrap();
    assert_eq!(seen.unwrap(), Retired::Stays(StaysFor::InUse));
    assert_eq!(lost.retires(&kept), Retired::Left);
}

#[test]
fn a_published_branch_stays_and_an_own_one_is_forgotten_only_as_it_was() {
    let lost = Lost::after(|copy| {
        support::write(copy, "shared.txt", b"committed\n");
        support::git(copy, &["commit", "--quiet", "-am", "own work"]);
    });
    let kept = lost.is_kept();
    let (branch, head) = (kept.branch.clone().unwrap(), kept.head.clone().unwrap());
    let forget = |head: &str| ade_git::forget_branch(&lost.repo.root, &branch, head).unwrap();
    assert!(!forget(&head), "it is checked out");
    assert_eq!(lost.retires(&kept), Retired::Left);
    assert!(!forget(&lost.base), "it stands elsewhere");
    lost.repo
        .git(&["update-ref", "refs/remotes/origin/task/a", &head]);
    assert!(!forget(&head), "it was published");
    lost.repo
        .git(&["update-ref", "-d", "refs/remotes/origin/task/a"]);
    assert!(forget(&head));
    assert_eq!(lost.repo.git(&["branch", "--list", "task/a"]), "");
}

#[test]
fn the_usual_tidying_never_takes_a_keepsake_or_its_copy() {
    let lost = Lost::after(an_hour_of_work);
    let kept = lost.is_kept();
    let points = Checkpoints::of(&lost.repo.root, LOSER).unwrap();
    points.forget().unwrap();
    let other = Checkpoints::of(&lost.repo.root, "session-b").unwrap();
    for note in ["one", "two", "three"] {
        other.clone().keeping(1).take(note).unwrap();
    }
    other.forget().unwrap();
    Checkpoints::sweep_the_old(&lost.repo.root).unwrap();
    let has = || Checkpoints::has_keepsake(&lost.repo.root, LOSER, &kept.point).unwrap();
    assert!(has());
    let held = Holders::now(vec![LOSER.to_owned()]);
    let collected = lost.pool.collect(&held, Duration::ZERO).unwrap();
    assert!(collected.removed.is_empty());
    let nobody = Holders::now(Vec::new());
    lost.pool.collect(&nobody, Duration::ZERO).unwrap();
    assert!(lost.slot.path.is_dir(), "unsaved work is never collected");
    Checkpoints::forget_keepsakes(&lost.repo.root, LOSER).unwrap();
    assert!(!has());
}

#[test]
fn who_is_sent_away_leaves_what_cannot_be_saved_beside() {
    let lost = Lost::after(|copy| {
        support::git(copy, &["switch", "--quiet", "--detach"]);
        support::write(copy, "shared.txt", b"loose\n");
        support::git(copy, &["commit", "--quiet", "-am", "loose"]);
        support::write(copy, "notes.db", b"only here\n");
        let film = File::create(copy.join("film.mov")).unwrap();
        film.set_len(TOO_LARGE).unwrap();
        support::write(copy, "new.txt", b"new\n");
    });
    let head = support::git(&lost.slot.path, &["rev-parse", "HEAD"]);
    let kept = lost
        .pool
        .takes_away(lost.slot.index, LOSER, &lost.base, |_| {})
        .unwrap();
    assert!(!lost.slot.path.exists());
    let branch = kept.branch.clone().unwrap();
    assert_eq!(lost.repo.git(&["rev-parse", &branch]), head, "its commits");
    let beside = lost.pool.taken_out().unwrap();
    let place = &beside[0].path;
    assert_eq!(read_in(place, "notes.db"), "only here\n");
    let film = fs::metadata(place.join("film.mov")).unwrap();
    assert_eq!(film.len(), TOO_LARGE);
    let again = lost.comes_back(&kept);
    assert_eq!(read_in(&again, "new.txt"), "new\n");
}

#[test]
fn a_copy_that_serves_somebody_else_is_left_alone() {
    let lost = Lost::after(|_| {});
    let kept = lost.is_kept();
    lost.pool.release(lost.slot.index, LOSER).unwrap();
    let next = lost.pool.acquire("session-b", "usta/b", "main", &[]);
    assert_eq!(next.unwrap().index, lost.slot.index);
    let touched = Cell::new(false);
    let seen = lost
        .pool
        .retire(lost.slot.index, LOSER, &kept, |_| touched.set(true));
    assert_eq!(seen.unwrap(), Retired::WasGone);
    assert!(!touched.get() && lost.slot.path.is_dir());
}
