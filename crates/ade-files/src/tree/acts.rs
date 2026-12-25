use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Component, Path, PathBuf};

use crate::save::settle;

const LONGEST_NAME: usize = 255;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadName {
    Empty,
    EndsWithASlash,
    LeadsAway,
    TooLong,
}

#[derive(Debug, thiserror::Error)]
pub enum NotMade {
    #[error("there is one of this name already")]
    Taken,
    #[error("this is no name for a file")]
    BadName(BadName),
    #[error("the folder may not be changed")]
    NoAccess,
    #[error("the file is not there any more")]
    Gone,
    #[error("an unsaved text has this name")]
    Unsaved,
    #[error("it could not be done: {0}")]
    Failed(#[source] io::Error),
}

impl From<io::Error> for NotMade {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::AlreadyExists => NotMade::Taken,
            io::ErrorKind::PermissionDenied => NotMade::NoAccess,
            io::ErrorKind::NotFound => NotMade::Gone,
            _ => NotMade::Failed(error),
        }
    }
}

pub fn check_name(name: &str) -> Result<(), BadName> {
    if name.trim().is_empty() {
        return Err(BadName::Empty);
    }
    if name.ends_with('/') {
        return Err(BadName::EndsWithASlash);
    }
    let is_plain = |part: Component<'_>| matches!(part, Component::Normal(_));
    if name.contains('\0') || !Path::new(name).components().all(is_plain) {
        return Err(BadName::LeadsAway);
    }
    match name.split('/').any(|part| part.len() > LONGEST_NAME) {
        true => Err(BadName::TooLong),
        false => Ok(()),
    }
}

fn place_for(folder: &Path, name: &str) -> Result<PathBuf, NotMade> {
    check_name(name).map_err(NotMade::BadName)?;
    let path = folder.join(name);
    if path.symlink_metadata().is_ok() {
        return Err(NotMade::Taken);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(path)
}

pub fn create_file(folder: &Path, name: &str) -> Result<PathBuf, NotMade> {
    let path = place_for(folder, name)?;
    File::options().write(true).create_new(true).open(&path)?;
    Ok(path)
}

pub fn create_folder(folder: &Path, name: &str) -> Result<PathBuf, NotMade> {
    let path = place_for(folder, name)?;
    fs::create_dir(&path)?;
    Ok(path)
}

fn is_the_same_file(one: &Path, other: &Path) -> bool {
    let known = |path: &Path| {
        let known = path.symlink_metadata().ok()?;
        Some((known.dev(), known.ino()))
    };
    known(one).is_some() && known(one) == known(other)
}

pub fn rename(from: &Path, to: &Path) -> Result<(), NotMade> {
    let name = to.file_name().and_then(|name| name.to_str());
    check_name(name.unwrap_or_default()).map_err(NotMade::BadName)?;
    if from == to {
        return Ok(());
    }
    if is_the_same_file(from, to) {
        return fs::rename(from, to).map_err(NotMade::from);
    }
    match settle(from, to) {
        Err(error) if error.kind() == io::ErrorKind::Unsupported => {
            if to.symlink_metadata().is_ok() {
                return Err(NotMade::Taken);
            }
            fs::rename(from, to).map_err(NotMade::from)
        }
        settled => settled.map_err(NotMade::from),
    }
}

pub fn count_files(folder: &Path, most: usize) -> usize {
    let mut count = 0;
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            match entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                true => folders.push(entry.path()),
                false => count += 1,
            }
            if count >= most {
                return count;
            }
        }
    }
    count
}
