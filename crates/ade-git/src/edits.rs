use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::error::GitError;
use crate::snapshot::{FileStatus, snapshot};

const COMES: &str = ".usta-comes";

fn is_gone<T>(done: io::Result<T>) -> io::Result<()> {
    match done {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn puts(from: &Path, to: &Path) -> io::Result<()> {
    let about = match fs::symlink_metadata(from) {
        Err(error) if error.kind() == ErrorKind::NotFound => return is_gone(fs::remove_file(to)),
        about => about?,
    };
    if about.is_dir() {
        return Ok(());
    }
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let comes = to.with_file_name(COMES);
    let made = match about.is_symlink() {
        true => fs::read_link(from).and_then(|leads| symlink(leads, &comes)),
        false => fs::copy(from, &comes).map(drop),
    };
    let put = made.and_then(|()| fs::rename(&comes, to));
    if put.is_err() {
        is_gone(fs::remove_file(&comes))?;
    }
    put
}

fn paths(file: &FileStatus) -> impl Iterator<Item = &str> {
    let old = file.old_path.as_deref();
    old.into_iter().chain([file.path.as_str()])
}

#[derive(Debug, Default)]
pub struct CameAlong {
    pub files: usize,
    pub first_failure: Option<GitError>,
}

pub fn bring_edits(from: &Path, to: &Path) -> Result<CameAlong, GitError> {
    let (here, there) = (snapshot(from)?, snapshot(to)?);
    let mut brought = CameAlong::default();
    if here.head != there.head || !there.is_clean() {
        return Ok(brought);
    }
    for file in &here.files {
        let mut paths = paths(file);
        let put = |path: &str| puts(&here.root.join(path), &there.root.join(path));
        match paths.try_for_each(put) {
            Ok(()) => brought.files += 1,
            Err(error) => {
                brought.first_failure.get_or_insert(error.into());
            }
        }
    }
    Ok(brought)
}
