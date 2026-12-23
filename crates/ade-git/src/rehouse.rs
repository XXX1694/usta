use std::fs;
use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::pool::project_key;
use crate::repo;
use crate::run::{Git, args};

pub fn rehouse(old: &Path, new: &Path, home_root: &Path) -> Result<bool, GitError> {
    let root = repo::root(&repo::open(new)?.main_repo()?)?;
    let new = new.canonicalize()?;
    let Some(old_root) = same_place_in(old, &new, &root) else {
        return Ok(false);
    };
    let slots = home_root.join(project_key(&old_root));
    if !slots.is_dir() {
        return Ok(false);
    }
    let slots = slots.canonicalize()?;
    let known_as = home_root.join(project_key(&root));
    if fs::symlink_metadata(&known_as).is_err() {
        link(&slots, &known_as)?;
    }
    let kept: Vec<PathBuf> = fs::read_dir(&slots)?
        .flatten()
        .map(|entry| entry.path())
        .filter(|slot| slot.join(".git").is_file())
        .collect();
    let paths: Vec<&str> = kept
        .iter()
        .map(|slot| repo::utf8(slot))
        .collect::<Result<_, _>>()?;
    if !paths.is_empty() {
        Git::at(&root).run(&args(&[&["worktree", "repair"], &paths]))?;
    }
    Ok(true)
}

fn same_place_in(old: &Path, new: &Path, root: &Path) -> Option<PathBuf> {
    let inside = new.strip_prefix(root).ok()?;
    if inside.as_os_str().is_empty() {
        return Some(old.to_owned());
    }
    old.ends_with(inside)
        .then(|| old.ancestors().nth(inside.components().count()))?
        .map(Path::to_path_buf)
}

#[cfg(unix)]
fn link(target: &Path, at: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, at)
}

#[cfg(not(unix))]
fn link(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_inside_a_repository_finds_where_the_repository_was() {
        let place = |old: &str, new: &str, root: &str| {
            same_place_in(Path::new(old), Path::new(new), Path::new(root))
        };
        assert_eq!(
            place("/a/shop", "/b/shop", "/b/shop"),
            Some("/a/shop".into())
        );
        assert_eq!(
            place("/a/mono/web/app", "/b/mono/web/app", "/b/mono"),
            Some("/a/mono".into())
        );
        assert_eq!(place("/a/elsewhere", "/b/mono/web", "/b/mono"), None);
    }
}
