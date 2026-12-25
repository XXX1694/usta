use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::backup;
use crate::diff::{self, FileDiff};
use crate::error::GitError;
use crate::hunk::Hunk;
use crate::patch;
use crate::repo;
use crate::run::{Git, args};
use crate::snapshot::ChangeKind;

pub(crate) const PATCH_FORMAT: [&str; 6] = [
    "--binary",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reverted {
    pub backup: PathBuf,
    unstaged: Vec<u8>,
}

pub fn revert_hunk(root: &Path, file: &FileDiff, hunk: usize) -> Result<Reverted, GitError> {
    let selected = file.hunks.get(hunk).ok_or(GitError::Stale)?;
    match file.kind {
        ChangeKind::Conflicted => Err(GitError::Conflicted(file.path.clone())),
        ChangeKind::Modified | ChangeKind::Renamed => revert_lines(root, &file.path, selected),
        _ => discard_file(root, file),
    }
}

pub fn discard_file(root: &Path, file: &FileDiff) -> Result<Reverted, GitError> {
    if file.kind == ChangeKind::Conflicted {
        return Err(GitError::Conflicted(file.path.clone()));
    }
    let path = repo::relative(&file.path)?;
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let current = diff::change(&repo, path)?.ok_or(GitError::Stale)?;
    if !same_change(&current, file) {
        return Err(GitError::Stale);
    }
    let mut paths = vec![path];
    if let Some(old) = &current.old_path {
        paths.push(repo::relative(old)?);
    }
    let committed = diff::is_committed(&repo, current.old_path.as_deref().unwrap_or(path))?;
    let target = root.join(path);
    let literal = Git::at(&root).literal();
    let patch = if committed {
        literal.run(&args(&[&["diff"], &PATCH_FORMAT, &["HEAD", "--"], &paths]))?
    } else if fs::symlink_metadata(&target).is_ok() {
        let compared = ["--", "/dev/null", path];
        Git::at(&root).differences(&args(&[&["diff", "--no-index"], &PATCH_FORMAT, &compared]))?
    } else {
        Vec::new()
    };
    let staged = ["diff", "--cached"];
    let unstaged = literal.run(&args(&[&staged, &PATCH_FORMAT, &["--"], &paths]))?;
    let backup = backup::write(&repo::git_dir(&repo)?, &patch)?;
    if committed {
        let restore = ["restore", "--source=HEAD", "--staged", "--worktree", "--"];
        literal.run(&args(&[&restore, &paths]))?;
    } else {
        let forget = ["rm", "--cached", "--force", "--quiet", "--ignore-unmatch"];
        literal.run(&args(&[&forget, &["--", path]]))?;
        remove(&target)?;
    }
    Ok(Reverted { backup, unstaged })
}

fn kept_together(root: &Path, whole: &[u8], unstaged: Vec<u8>) -> Result<Reverted, GitError> {
    let repo = repo::open(root)?;
    let backup = backup::write(&repo::git_dir(&repo)?, whole)?;
    Ok(Reverted { backup, unstaged })
}

pub fn discard_every(root: &Path, files: &[FileDiff]) -> Result<Reverted, GitError> {
    let (mut whole, mut unstaged) = (Vec::new(), Vec::new());
    for file in files {
        match discard_file(root, file) {
            Ok(reverted) => {
                whole.extend(fs::read(&reverted.backup)?);
                unstaged.extend(reverted.unstaged);
            }
            Err(error) => {
                restore(root, &kept_together(root, &whole, unstaged)?)?;
                return Err(error);
            }
        }
    }
    kept_together(root, &whole, unstaged)
}

pub fn restore(root: &Path, reverted: &Reverted) -> Result<(), GitError> {
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git = Git::at(&root);
    let apply = ["apply", "--whitespace=nowarn"];
    let cached = ["apply", "--cached", "--whitespace=nowarn"];
    let worktree = fs::read(&reverted.backup)?;
    let steps = [(&apply[..], &worktree), (&cached[..], &reverted.unstaged)];
    let mut fed = Vec::new();
    for (command, patch) in steps {
        if patch.is_empty() {
            continue;
        }
        let checked = git.feed(&args(&[command, &["--check", "-"]]), patch)?;
        if !checked {
            return Err(GitError::Stale);
        }
        fed.push((command, patch));
    }
    for (command, patch) in fed {
        if !git.feed(&args(&[command, &["-"]]), patch)? {
            return Err(GitError::Stale);
        }
    }
    Ok(())
}

fn revert_lines(root: &Path, path: &str, hunk: &Hunk) -> Result<Reverted, GitError> {
    let path = repo::relative(path)?;
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git = Git::at(&root);
    let literal = Git::at(&root).literal();
    let backup = backup::write(&repo::git_dir(&repo)?, patch::hunk(path, hunk).as_bytes())?;
    let patch_file = repo::utf8(&backup)?;
    let reverse = ["apply", "--reverse", "--whitespace=nowarn"];
    let applies = git.succeeds(&args(&[&reverse, &["--check", patch_file]]));
    if !matches!(applies, Ok(true)) {
        fs::remove_file(&backup)?;
        return Err(applies.err().unwrap_or(GitError::Stale));
    }
    let staged = match staged_side(&git, &literal, path, patch_file) {
        Ok(staged) => staged,
        Err(error) => {
            fs::remove_file(&backup)?;
            return Err(error);
        }
    };
    let unstaged = if staged == Staged::WithTheHunk {
        fs::read(&backup)?
    } else {
        Vec::new()
    };
    git.run(&args(&[&reverse, &[patch_file]]))?;
    if staged == Staged::WithTheHunk {
        git.run(&args(&[&reverse, &["--cached", patch_file]]))?;
    }
    Ok(Reverted { backup, unstaged })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Staged {
    WithoutTheHunk,
    WithTheHunk,
}

fn staged_side(
    git: &Git<'_>,
    literal: &Git<'_>,
    path: &str,
    patch_file: &str,
) -> Result<Staged, GitError> {
    if !literal.succeeds(&["ls-files", "--error-unmatch", "--", path])? {
        return Ok(Staged::WithoutTheHunk);
    }
    let check = ["apply", "--cached", "--check", "--whitespace=nowarn"];
    if git.succeeds(&args(&[&check, &["--reverse", patch_file]]))? {
        return Ok(Staged::WithTheHunk);
    }
    if git.succeeds(&args(&[&check, &[patch_file]]))? {
        return Ok(Staged::WithoutTheHunk);
    }
    Err(GitError::PartlyStaged(path.to_owned()))
}

fn same_change(current: &FileDiff, seen: &FileDiff) -> bool {
    class(current.kind) == class(seen.kind)
        && current.old_path == seen.old_path
        && current.binary == seen.binary
        && current.too_large == seen.too_large
        && current.hunks == seen.hunks
}

fn class(kind: ChangeKind) -> ChangeKind {
    if kind == ChangeKind::Untracked {
        ChangeKind::Added
    } else {
        kind
    }
}

fn remove(path: &Path) -> Result<(), GitError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}
