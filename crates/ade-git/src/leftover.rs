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
    is_ours: bool,
    born: SystemTime,
}

impl Lock {
    fn at(path: PathBuf) -> Option<Self> {
        let found = fs::symlink_metadata(&path).ok()?;
        Some(Self {
            path,
            is: (found.dev(), found.ino()),
            is_ours: found.uid() == unsafe { libc::geteuid() },
            born: found.created().or_else(|_| found.modified()).ok()?,
        })
    }

    fn still_stands(&self) -> bool {
        fs::symlink_metadata(&self.path).is_ok_and(|found| (found.dev(), found.ino()) == self.is)
    }

    fn is_of_the_merge(&self, since: SystemTime) -> bool {
        (since..=SystemTime::now()).contains(&self.born)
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
        .filter(|lock| lock.is_ours && lock.is_of_the_merge(since))
        .collect();
    let begun = Instant::now();
    while !left.is_empty() && begun.elapsed() < QUIET_FOR {
        thread::sleep(LOOKS_AGAIN);
        left.retain(Lock::still_stands);
    }
    if left.is_empty() || !falls_silent(&worktrees_of(root, &common)) {
        return Ok(());
    }
    let nobody_has = |lock: &&Lock| lock.still_stands() && !is_open(&lock.path);
    for lock in left.iter().filter(nobody_has) {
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
        .any(|process| match processes::folder_of(process) {
            Some(folder) => places.iter().any(|place| folder.starts_with(place)),
            None => processes::is_git(process),
        })
}

#[cfg(not(target_os = "macos"))]
fn a_git_lives_in(_: &[PathBuf]) -> bool {
    true
}

#[cfg(target_os = "macos")]
fn is_open(file: &Path) -> bool {
    processes::have_open(file)
}

#[cfg(not(target_os = "macos"))]
fn is_open(_: &Path) -> bool {
    true
}

#[cfg(target_os = "macos")]
mod processes {
    use std::ffi::{CStr, CString, OsStr, c_char, c_int, c_void};
    use std::mem::{MaybeUninit, size_of};
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::{Path, PathBuf};

    const GIT: &[u8] = b"git";
    const HELPER: &[u8] = b"git-";
    const LONGEST_NAME: usize = 64;
    const SPARE: usize = 64;
    const EVERY_PROCESS: u32 = 1;

    unsafe extern "C" {
        fn proc_listpidspath(
            kind: u32,
            of: u32,
            path: *const c_char,
            flags: u32,
            found: *mut c_void,
            room: c_int,
        ) -> c_int;
    }

    pub(super) fn have_open(file: &Path) -> bool {
        let Ok(path) = CString::new(file.as_os_str().as_bytes()) else {
            return true;
        };
        let mut found = [0_i32; SPARE];
        let room = i32::try_from(size_of_val(&found)).unwrap_or_default();
        let filled = unsafe {
            proc_listpidspath(
                EVERY_PROCESS,
                0,
                path.as_ptr(),
                0,
                found.as_mut_ptr().cast(),
                room,
            )
        };
        filled != 0
    }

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
    fn a_clock_that_goes_ahead_holds_nobody_up() {
        isolate();
        let home = tempfile::tempdir().unwrap();
        Git::at(home.path()).run(&["init", "--quiet"]).unwrap();
        let since = SystemTime::now();
        let lock = home.path().join(".git/HEAD.lock");
        fs::write(&lock, "").unwrap();
        let told = Lock::at(lock).unwrap();
        assert!(told.is_ours && told.is_of_the_merge(since));
        let ahead = Lock {
            born: since + Duration::from_secs(3_600),
            ..told
        };
        assert!(
            !ahead.is_of_the_merge(since),
            "whoever wrote it, not this merge"
        );
        let begun = Instant::now();
        clears_locks(home.path(), None, since).unwrap();
        assert!(begun.elapsed() < QUIET_FOR * 5, "{:?}", begun.elapsed());
    }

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

        let open = fs::File::open(&own).unwrap();
        clears();
        assert!(own.exists(), "a program that is not git has it open");
        drop(open);
        clears();
        assert!(!own.exists());
    }
}
