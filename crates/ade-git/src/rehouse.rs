use std::fs;
use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::pool::project_key;
use crate::repo;
use crate::run::{Git, args};

const POINTER: &str = "gitdir: ";

pub fn rehouse(moved: &Path, home_root: &Path) -> Result<bool, GitError> {
    let main = repo::open(moved)?.main_repo()?;
    let (root, common) = (repo::root(&main)?, repo::common_dir(&main)?);
    let Ok(home_root) = home_root.canonicalize() else {
        return Ok(false);
    };
    let known_as = home_root.join(project_key(&root));
    let mut found = false;
    for pool in folders_in(&home_root)? {
        let mut kept = folders_in(&pool)?;
        kept.retain(|slot| belongs_to(&common, slot));
        if kept.is_empty() {
            continue;
        }
        if fs::symlink_metadata(&known_as).is_err() {
            link(&pool, &known_as)?;
            found = true;
        }
        kept.retain(|slot| !is_joined(&common, slot));
        if kept.is_empty() {
            continue;
        }
        let paths: Vec<&str> = kept
            .iter()
            .map(|slot| repo::utf8(slot))
            .collect::<Result<_, _>>()?;
        Git::at(&root).run(&args(&[&["worktree", "repair"], &paths]))?;
        found = true;
    }
    Ok(found)
}

fn folders_in(place: &Path) -> Result<Vec<PathBuf>, GitError> {
    let mut folders = Vec::new();
    for entry in fs::read_dir(place)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        }
    }
    folders.sort_unstable();
    Ok(folders)
}

fn pointer_of(slot: &Path) -> Option<PathBuf> {
    let pointer = fs::read_to_string(slot.join(".git")).ok()?;
    Some(PathBuf::from(pointer.strip_prefix(POINTER)?.trim_end()))
}

fn kept_as(common: &Path, slot: &Path) -> Option<PathBuf> {
    Some(
        common
            .join("worktrees")
            .join(pointer_of(slot)?.file_name()?),
    )
}

fn belongs_to(common: &Path, slot: &Path) -> bool {
    let known = kept_as(common, slot).and_then(|kept| fs::read_to_string(kept.join("gitdir")).ok());
    known.is_some_and(|known| is_same(Path::new(known.trim_end()), &slot.join(".git")))
}

fn is_joined(common: &Path, slot: &Path) -> bool {
    let ends = pointer_of(slot).zip(kept_as(common, slot));
    ends.is_some_and(|(pointer, kept)| is_same(&pointer, &kept))
}

fn is_same(one: &Path, other: &Path) -> bool {
    let (one, other) = (one.canonicalize(), other.canonicalize());
    one.is_ok_and(|one| other.is_ok_and(|other| one == other))
}

#[cfg(unix)]
fn link(target: &Path, at: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, at)
}

#[cfg(not(unix))]
fn link(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}
