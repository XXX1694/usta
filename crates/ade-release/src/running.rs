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
    use std::process::Command;

    use super::*;

    #[test]
    fn a_program_is_found_by_its_path_while_it_runs() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().canonicalize().unwrap().join("Usta");
        std::fs::copy("/bin/sleep", &program).unwrap();
        assert!(!is_running(&program));
        let mut child = Command::new(&program).arg("30").spawn().unwrap();
        assert!(is_running(&program));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(!is_running(&program));
    }
}
