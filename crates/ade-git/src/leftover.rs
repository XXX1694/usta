use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::error::GitError;
use crate::repo;

const OF_THIS_WORKTREE: [&str; 4] = [
    "index.lock",
    "HEAD.lock",
    "ORIG_HEAD.lock",
    "AUTO_MERGE.lock",
];
const OF_ALL_WORKTREES: &str = "packed-refs.lock";
const WORKTREES: &str = "worktrees";
const LEADS_TO: &str = "gitdir";
const QUIET_FOR: Duration = Duration::from_secs(2);
const WAITS_FOR_OTHERS: Duration = Duration::from_secs(5);
const LOOKS_AGAIN: Duration = Duration::from_millis(50);

struct Lock {
    path: PathBuf,
    is: (u64, u64),
    born: SystemTime,
}

impl Lock {
    fn at(path: PathBuf) -> Option<Self> {
        let found = fs::symlink_metadata(&path).ok()?;
        Some(Self {
            path,
            is: (found.dev(), found.ino()),
            born: found.created().or_else(|_| found.modified()).ok()?,
        })
    }

    fn still_stands(&self) -> bool {
        fs::symlink_metadata(&self.path).is_ok_and(|found| (found.dev(), found.ino()) == self.is)
    }

    fn is_quiet(&self) -> bool {
        let age = SystemTime::now().duration_since(self.born);
        age.is_ok_and(|age| age >= QUIET_FOR)
    }
}

pub(crate) fn clears_locks(
    root: &Path,
    branch: Option<&str>,
    since: SystemTime,
) -> Result<(), GitError> {
    let repo = repo::open(root)?;
    let (own, common) = (repo::git_dir(&repo)?, repo::common_dir(&repo)?);
    let shared = branch.map(|branch| format!("{branch}.lock"));
    let shared = shared.into_iter().chain([OF_ALL_WORKTREES.to_owned()]);
    let mut left: Vec<Lock> = OF_THIS_WORKTREE
        .iter()
        .map(|name| own.join(name))
        .chain(shared.map(|name| common.join(name)))
        .filter_map(Lock::at)
        .filter(|lock| lock.born >= since)
        .collect();
    while !left.iter().all(Lock::is_quiet) {
        thread::sleep(LOOKS_AGAIN);
        left.retain(Lock::still_stands);
    }
    if left.is_empty() || !falls_silent(&worktrees_of(root, &common)) {
        return Ok(());
    }
    for lock in left.iter().filter(|lock| lock.still_stands()) {
        fs::remove_file(&lock.path)?;
    }
    Ok(())
}

fn falls_silent(places: &[PathBuf]) -> bool {
    let begun = Instant::now();
    while a_git_lives_in(places) {
        if begun.elapsed() >= WAITS_FOR_OTHERS {
            return false;
        }
        thread::sleep(LOOKS_AGAIN);
    }
    true
}

fn worktrees_of(root: &Path, common: &Path) -> Vec<PathBuf> {
    let main = common.parent().map(Path::to_path_buf);
    let linked = fs::read_dir(common.join(WORKTREES)).into_iter().flatten();
    let linked = linked.flatten().filter_map(|entry| {
        let leads = fs::read_to_string(entry.path().join(LEADS_TO)).ok()?;
        Path::new(leads.trim()).parent().map(Path::to_path_buf)
    });
    [root.to_path_buf(), common.to_path_buf()]
        .into_iter()
        .chain(main)
        .chain(linked)
        .filter_map(|place| place.canonicalize().ok())
        .collect()
}

#[cfg(target_os = "macos")]
fn a_git_lives_in(places: &[PathBuf]) -> bool {
    let Some(all) = processes::all() else {
        return true;
    };
    all.into_iter()
        .filter(|process| processes::is_git(*process))
        .filter_map(processes::folder_of)
        .any(|folder| places.iter().any(|place| folder.starts_with(place)))
}

#[cfg(not(target_os = "macos"))]
fn a_git_lives_in(_: &[PathBuf]) -> bool {
    true
}

#[cfg(target_os = "macos")]
mod processes {
    use std::ffi::{CStr, OsStr};
    use std::mem::{MaybeUninit, size_of};
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::PathBuf;

    const GIT: &[u8] = b"git";
    const HELPER: &[u8] = b"git-";
    const LONGEST_NAME: usize = 64;
    const SPARE: usize = 64;

    pub(super) fn all() -> Option<Vec<i32>> {
        let known = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
        let room = usize::try_from(known).ok()? + SPARE;
        let mut found = vec![0_i32; room];
        let bytes = i32::try_from(room * size_of::<i32>()).ok()?;
        let count = unsafe { libc::proc_listallpids(found.as_mut_ptr().cast(), bytes) };
        found.truncate(usize::try_from(count).ok().filter(|count| *count > 0)?);
        Some(found)
    }

    pub(super) fn is_git(process: i32) -> bool {
        let mut name = [0_u8; LONGEST_NAME];
        let room = u32::try_from(LONGEST_NAME).unwrap_or_default();
        let length = unsafe { libc::proc_name(process, name.as_mut_ptr().cast(), room) };
        let name = &name[..usize::try_from(length)
            .unwrap_or_default()
            .min(LONGEST_NAME)];
        name == GIT || name.starts_with(HELPER)
    }

    pub(super) fn folder_of(process: i32) -> Option<PathBuf> {
        let mut found = MaybeUninit::<libc::proc_vnodepathinfo>::zeroed();
        let size = i32::try_from(size_of::<libc::proc_vnodepathinfo>()).ok()?;
        let filled = unsafe {
            libc::proc_pidinfo(
                process,
                libc::PROC_PIDVNODEPATHINFO,
                0,
                found.as_mut_ptr().cast(),
                size,
            )
        };
        if filled != size {
            return None;
        }
        let found = unsafe { found.assume_init() };
        let path = found.pvi_cdir.vip_path.as_ptr().cast();
        let path = unsafe { CStr::from_ptr(path) };
        Some(PathBuf::from(OsStr::from_bytes(path.to_bytes())))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;
    use crate::run::{Git, isolate};

    #[test]
    fn a_lock_goes_only_when_no_git_works_in_any_worktree() {
        isolate();
        let home = tempfile::tempdir().unwrap();
        let base = home.path().canonicalize().unwrap();
        let (main, linked) = (base.join("main"), base.join("linked"));
        fs::create_dir(&main).unwrap();
        let git = Git::at(&main);
        git.run(&["init", "--quiet", "--initial-branch=main"])
            .unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "one"])
            .unwrap();
        let add = ["worktree", "add", "--quiet", "-b", "side"];
        git.run(&[&add[..], &[linked.to_str().unwrap()]].concat())
            .unwrap();
        let since = SystemTime::now();
        let own = main.join(".git/worktrees/linked/HEAD.lock");
        let shared = main.join(".git/refs/heads/side.lock");
        let of_another = main.join(".git/HEAD.lock");
        for lock in [&own, &shared, &of_another] {
            fs::write(lock, "").unwrap();
        }
        let mut works = Command::new("git")
            .args(["cat-file", "--batch"])
            .current_dir(&main)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let clears = || clears_locks(&linked, Some("refs/heads/side"), since).unwrap();
        clears();
        assert!(
            own.exists() && shared.exists(),
            "a git works in the project"
        );
        works.kill().unwrap();
        works.wait().unwrap();
        clears();
        assert!(!own.exists() && !shared.exists());
        assert!(of_another.exists(), "it belongs to another worktree");
        fs::write(&own, "").unwrap();
        clears_locks(&linked, Some("refs/heads/side"), SystemTime::now()).unwrap();
        assert!(own.exists(), "it is older than the merge");
    }
}
