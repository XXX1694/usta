use std::collections::HashSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use super::files::{Links, covers, files_in};
use super::shadow::{RETURN_INDEX, Shadow, fed};
use crate::error::GitError;
use crate::repo;

const STAGING: &str = "going-back";
const EVERYTHING: u32 = 0o777;
const RUNNABLE: u32 = 0o111;
const READABLE: u32 = 0o444;

#[derive(Debug, Default)]
pub(super) struct Way {
    pub(super) written: Vec<String>,
    pub(super) removed: Vec<String>,
    pub(super) kept: Vec<String>,
    pub(super) failed: Vec<String>,
}

pub(super) struct Going<'a> {
    pub(super) root: &'a Path,
    pub(super) shadow: &'a Shadow,
    pub(super) now: HashSet<String>,
    pub(super) unknown_now: &'a [String],
    pub(super) unknown_then: &'a [String],
    pub(super) may_remove: bool,
}

impl Going<'_> {
    pub(super) fn plan(&self, from: &str, to: &str) -> Result<Way, GitError> {
        let mut way = Way::default();
        let mut wanted = Vec::new();
        let unknown = |places: &[String], path: &str| places.iter().any(|it| covers(it, path));
        for change in self.shadow.differences(from, to)? {
            repo::relative(&change.path)?;
            if !change.is_gone {
                wanted.push(change.path);
            } else if self.may_remove && !unknown(self.unknown_then, &change.path) {
                way.removed.push(change.path);
            } else {
                way.kept.push(change.path);
            }
        }
        let removed: HashSet<&str> = way.removed.iter().map(String::as_str).collect();
        for path in wanted {
            if unknown(self.unknown_now, &path) || self.is_in_the_way(&path, &removed) {
                way.kept.push(path);
            } else {
                way.written.push(path);
            }
        }
        Ok(way)
    }

    fn is_in_the_way(&self, path: &str, removed: &HashSet<&str>) -> bool {
        let mut folder = Path::new(path).parent();
        while let Some(inside) = folder.filter(|inside| !inside.as_os_str().is_empty()) {
            let about = fs::symlink_metadata(self.root.join(inside));
            let inside_name = inside.to_string_lossy();
            if about.is_ok_and(|about| !about.is_dir()) {
                return !removed.contains(&*inside_name);
            }
            folder = inside.parent();
        }
        let file = self.root.join(path);
        let Ok(about) = fs::symlink_metadata(&file) else {
            return false;
        };
        if !about.is_dir() {
            return !self.now.contains(path);
        }
        let mut inside = Vec::new();
        files_in(&file, self.root, &mut inside);
        inside.iter().any(|name| !removed.contains(name.as_str()))
    }

    pub(super) fn go(&self, to: &str, mut way: Way) -> Result<Way, GitError> {
        let staging = self.shadow.own(STAGING);
        clear(&staging)?;
        self.shadow.run_aside(&["read-tree", to], &[])?;
        let prefix = format!("--prefix={}/", staging.display());
        let lay_out = ["checkout-index", "--force", "-z", "--stdin", &prefix];
        let laid = self.shadow.run_aside(&lay_out, &fed(&way.written));
        let _ = fs::remove_file(self.shadow.own(RETURN_INDEX));
        if let Err(error) = laid {
            clear(&staging)?;
            return Err(error);
        }
        let (blocking, others): (Vec<String>, Vec<String>) = std::mem::take(&mut way.removed)
            .into_iter()
            .partition(|gone| way.written.iter().any(|path| clash(gone, path)));
        self.remove_all(blocking, &mut way);
        for path in std::mem::take(&mut way.written) {
            match put(&staging.join(&path), &self.root.join(&path)) {
                Ok(()) => way.written.push(path),
                Err(error) => way.failed.push(format!("{path}: {error}")),
            }
        }
        self.remove_all(others, &mut way);
        clear(&staging)?;
        Ok(way)
    }

    fn remove_all(&self, paths: Vec<String>, way: &mut Way) {
        for path in paths {
            match self.remove(&path) {
                Ok(()) => way.removed.push(path),
                Err(error) => way.failed.push(format!("{path}: {error}")),
            }
        }
    }

    fn remove(&self, path: &str) -> io::Result<()> {
        if Links::under(self.root).lead_to(path) {
            return Ok(());
        }
        let file = self.root.join(path);
        match fs::remove_file(&file) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let mut folder = file.parent();
        while let Some(empty) = folder.filter(|folder| *folder != self.root) {
            if fs::remove_dir(empty).is_err() {
                break;
            }
            folder = empty.parent();
        }
        Ok(())
    }
}

fn clash(gone: &str, path: &str) -> bool {
    let is_under = |inner: &str, outer: &str| {
        inner
            .strip_prefix(outer)
            .is_some_and(|rest| rest.starts_with('/'))
    };
    is_under(gone, path) || is_under(path, gone)
}

fn clear(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn put(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let about = fs::symlink_metadata(from)?;
    if let Ok(old) = fs::symlink_metadata(to) {
        if old.is_dir() {
            fs::remove_dir(to)?;
        } else if old.is_file() && about.is_file() {
            fs::set_permissions(from, permissions(&old, &about))?;
        }
    }
    match fs::rename(from, to) {
        Err(error) if error.kind() == ErrorKind::CrossesDevices => {
            let beside = beside(to);
            if about.is_symlink() {
                symlink(fs::read_link(from)?, &beside)?;
            } else {
                fs::copy(from, &beside)?;
            }
            fs::rename(&beside, to)
        }
        done => done,
    }
}

fn permissions(old: &fs::Metadata, new: &fs::Metadata) -> fs::Permissions {
    let kept = old.permissions().mode() & EVERYTHING & !RUNNABLE;
    let runs = new.permissions().mode() & RUNNABLE != 0;
    let mode = if runs {
        kept | ((kept & READABLE) >> 2)
    } else {
        kept
    };
    fs::Permissions::from_mode(mode)
}

fn beside(to: &Path) -> PathBuf {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    to.with_file_name(format!(".{name}.usta-{}", std::process::id()))
}
