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
        let kept: Vec<PathBuf> = folders_in(&pool)?
            .into_iter()
            .filter(|slot| belongs_to(&common, slot))
            .collect();
        if kept.is_empty() {
            continue;
        }
        if fs::symlink_metadata(&known_as).is_err() {
            link(&pool, &known_as)?;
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

fn belongs_to(common: &Path, slot: &Path) -> bool {
    let entry = slot.join(".git");
    let Ok(pointer) = fs::read_to_string(&entry) else {
        return false;
    };
    let name = pointer
        .strip_prefix(POINTER)
        .and_then(|admin| Path::new(admin.trim_end()).file_name());
    let Some(name) = name else {
        return false;
    };
    let kept = common.join("worktrees").join(name).join("gitdir");
    let Ok(known) = fs::read_to_string(kept) else {
        return false;
    };
    let same = |path: &Path| path.canonicalize().ok();
    same(Path::new(known.trim_end())).is_some_and(|known| Some(known) == same(&entry))
}

#[cfg(unix)]
fn link(target: &Path, at: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, at)
}

#[cfg(not(unix))]
fn link(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}
