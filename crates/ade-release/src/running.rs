use std::path::Path;

#[cfg(target_os = "macos")]
pub(crate) fn is_running(program: &Path) -> bool {
    let own = i32::try_from(std::process::id()).unwrap_or_default();
    let mut everyone = everyone().into_iter().filter(|pid| *pid > 0 && *pid != own);
    everyone.any(|pid| path_of(pid).is_some_and(|path| path == program))
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn is_running(_: &Path) -> bool {
    false
}

#[cfg(target_os = "macos")]
fn everyone() -> Vec<i32> {
    const SPARE: usize = 64;
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    let mut pids = vec![0_i32; usize::try_from(count).unwrap_or_default() + SPARE];
    let bytes = i32::try_from(std::mem::size_of_val(pids.as_slice())).unwrap_or(i32::MAX);
    let found = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
    pids.truncate(usize::try_from(found).unwrap_or_default());
    pids
}

#[cfg(target_os = "macos")]
fn path_of(pid: i32) -> Option<std::path::PathBuf> {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt as _;

    const LONGEST: usize = 4_096;
    let mut path = vec![0_u8; LONGEST];
    let room = u32::try_from(LONGEST).unwrap_or_default();
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), room) };
    path.truncate(usize::try_from(length).unwrap_or_default());
    (!path.is_empty()).then(|| OsString::from_vec(path).into())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::os::unix::fs::MetadataExt as _;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::thread::sleep;
    use std::time::Duration;

    use super::*;

    const WAITS: &str = "USTA_TEST_WAITS";
    const KEPT: &str = "usta-stand-ins/runs";
    const WAITING: [&str; 2] = ["--exact", "running::tests::waits_when_it_is_told_to"];

    struct Runs(Child);

    impl Drop for Runs {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn waits_when_it_is_told_to() {
        if std::env::var_os(WAITS).is_some() {
            sleep(Duration::from_secs(60));
        }
    }

    fn these_tests(program: &Path) -> Command {
        let mut command = Command::new(program);
        command.args(WAITING).stdout(Stdio::null());
        command
    }

    fn a_copy_of_these_tests_that_macos_knows() -> (PathBuf, File) {
        let own = std::env::current_exe().unwrap();
        let built = fs::metadata(&own).unwrap();
        let build = format!("{}-{}-{}", built.len(), built.mtime(), built.mtime_nsec());
        let folder = std::env::temp_dir().canonicalize().unwrap();
        let folder = folder.join(KEPT).join(build);
        fs::create_dir_all(&folder).unwrap();
        let one_run_of_this_test_at_a_time = File::create(folder.join("alone")).unwrap();
        one_run_of_this_test_at_a_time.lock().unwrap();
        let kept = folder.join("Usta");
        if !kept.exists() {
            let new = tempfile::NamedTempFile::new_in(&folder).unwrap();
            fs::copy(&own, new.path()).unwrap();
            new.persist(&kept).unwrap();
            let _ = these_tests(&kept).status();
        }
        (kept, one_run_of_this_test_at_a_time)
    }

    #[test]
    fn a_program_is_found_by_its_path_while_it_runs() {
        let (program, _alone) = a_copy_of_these_tests_that_macos_knows();
        assert!(!is_running(&program));
        let runs = Runs(these_tests(&program).env(WAITS, "1").spawn().unwrap());
        assert!(is_running(&program));
        drop(runs);
        assert!(!is_running(&program));
    }
}
