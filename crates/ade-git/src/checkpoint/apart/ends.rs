use std::fs::{self, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

const OPEN: u32 = 0o700;

pub(super) fn ends_who_lives_in(place: &Path) {
    let own = i32::try_from(std::process::id()).unwrap_or_default();
    let lives_here = |process: &i32| {
        *process > 1
            && *process != own
            && folder_of(*process).is_some_and(|folder| folder.starts_with(place))
    };
    for process in all().into_iter().filter(lives_here) {
        unsafe {
            libc::kill(process, libc::SIGKILL);
        }
    }
}

#[cfg(target_os = "macos")]
fn all() -> Vec<i32> {
    crate::processes::all().unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn folder_of(process: i32) -> Option<PathBuf> {
    crate::processes::folder_of(process)
}

#[cfg(not(target_os = "macos"))]
fn all() -> Vec<i32> {
    let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
    let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
    names.filter_map(|name| name.parse().ok()).collect()
}

#[cfg(not(target_os = "macos"))]
fn folder_of(process: i32) -> Option<PathBuf> {
    fs::read_link(format!("/proc/{process}/cwd")).ok()
}

pub(super) fn removes(folder: &Path) -> bool {
    let is_gone = || match fs::remove_dir_all(folder) {
        Err(error) => error.kind() == ErrorKind::NotFound,
        Ok(()) => true,
    };
    if is_gone() {
        return true;
    }
    opens(folder);
    is_gone()
}

fn opens(folder: &Path) {
    let is_folder = fs::symlink_metadata(folder).is_ok_and(|about| about.is_dir());
    if !is_folder {
        return;
    }
    let _ = fs::set_permissions(folder, Permissions::from_mode(OPEN));
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        opens(&entry.path());
    }
}
