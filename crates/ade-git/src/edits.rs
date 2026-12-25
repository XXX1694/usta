use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::error::GitError;
use crate::snapshot::{FileStatus, snapshot};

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
    is_gone(fs::remove_file(to))?;
    match about.is_symlink() {
        true => symlink(fs::read_link(from)?, to),
        false => fs::copy(from, to).map(drop),
    }
}

fn paths(file: &FileStatus) -> impl Iterator<Item = &str> {
    let old = file.old_path.as_deref();
    old.into_iter().chain([file.path.as_str()])
}

pub fn bring_edits(from: &Path, to: &Path) -> Result<usize, GitError> {
    let (here, there) = (snapshot(from)?, snapshot(to)?);
    if here.head != there.head || !there.is_clean() {
        return Ok(0);
    }
    for path in here.files.iter().flat_map(paths) {
        puts(&here.root.join(path), &there.root.join(path))?;
    }
    Ok(here.files.len())
}
