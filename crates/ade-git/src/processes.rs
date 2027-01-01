use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
mod mac;
#[cfg(not(target_os = "macos"))]
mod proc;

#[cfg(target_os = "macos")]
use mac as system;
#[cfg(not(target_os = "macos"))]
use proc as system;

const GIT: &[u8] = b"git";
const HELPER: &[u8] = b"git-";

pub(crate) fn have_open(file: &Path) -> bool {
    system::have_open(file)
}

pub(crate) fn all() -> Option<Vec<i32>> {
    system::all()
}

pub(crate) fn folder_of(process: i32) -> Option<PathBuf> {
    system::folder_of(process)
}

pub(crate) fn is_git(process: i32) -> bool {
    let name = system::name_of(process);
    name == GIT || name.starts_with(HELPER)
}

fn lives(process: i32) -> bool {
    !system::name_of(process).is_empty()
}

pub(crate) fn stand_in(folder: &Path) -> bool {
    let all = all().unwrap_or_default();
    let others = all.into_iter().filter(|process| !is_git(*process));
    let mut folders = others.filter_map(folder_of);
    folders.any(|place| place.starts_with(folder))
}

pub(crate) fn of_group(leader: u32) -> Vec<i32> {
    let Ok(leader) = i32::try_from(leader) else {
        return Vec::new();
    };
    let mut found = system::of_group(leader);
    found.retain(|process| *process != 0 && *process != leader && lives(*process));
    found
}
