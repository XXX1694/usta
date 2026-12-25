use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash as _, Hasher as _};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::backup;
use crate::diff::{self, FileDiff};
use crate::error::GitError;
use crate::repo;
use crate::revert::{PATCH_FORMAT, Reverted, same_change};
use crate::run::{Git, args};
use crate::snapshot::ChangeKind;

#[derive(Debug, thiserror::Error)]
#[error("{error}")]
pub struct Stopped {
    #[source]
    pub error: GitError,
    pub left: Option<Left>,
}

#[derive(Debug)]
pub struct Left {
    pub files: usize,
    pub reverted: Reverted,
}

impl From<GitError> for Box<Stopped> {
    fn from(error: GitError) -> Self {
        Box::new(Stopped { error, left: None })
    }
}

struct Leaving {
    paths: Vec<String>,
    is_committed: bool,
    stood: Option<u64>,
    patch: Vec<u8>,
    unstaged: Vec<u8>,
}

fn stands(file: &Path) -> Result<Option<u64>, GitError> {
    let about = match fs::symlink_metadata(file) {
        Ok(about) => about,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut hasher = DefaultHasher::new();
    if about.is_symlink() {
        fs::read_link(file)?.hash(&mut hasher);
    } else if about.is_file() {
        fs::read(file)?.hash(&mut hasher);
    }
    Ok(Some(hasher.finish()))
}

fn remove(path: &Path) -> Result<(), GitError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn applies(git: &Git<'_>, options: &[&str], patch: &[u8]) -> Result<bool, GitError> {
    if patch.is_empty() {
        return Ok(true);
    }
    let apply = ["apply", "--whitespace=nowarn"];
    Ok(
        git.feed(&args(&[&apply, options, &["--check", "-"]]), patch)?
            && git.feed(&args(&[&apply, options, &["-"]]), patch)?,
    )
}

impl Leaving {
    fn of(
        (repo, root): (&gix::Repository, &Path),
        stood: Option<u64>,
        current: &FileDiff,
    ) -> Result<Self, GitError> {
        let path = repo::relative(&current.path)?;
        let mut paths = vec![path];
        if let Some(old) = &current.old_path {
            paths.push(repo::relative(old)?);
        }
        let from = current.old_path.as_deref().unwrap_or(path);
        let is_committed = diff::is_committed(repo, from)?;
        let literal = Git::at(root).literal();
        let patch = if is_committed {
            literal.run(&args(&[&["diff"], &PATCH_FORMAT, &["HEAD", "--"], &paths]))?
        } else if stood.is_some() {
            let compared = ["--", "/dev/null", path];
            let new = args(&[&["diff", "--no-index"], &PATCH_FORMAT, &compared]);
            Git::at(root).differences(&new)?
        } else {
            Vec::new()
        };
        let staged = ["diff", "--cached"];
        let unstaged = literal.run(&args(&[&staged, &PATCH_FORMAT, &["--"], &paths]))?;
        Ok(Self {
            paths: paths.into_iter().map(str::to_owned).collect(),
            is_committed,
            stood,
            patch,
            unstaged,
        })
    }

    fn goes(&self, root: &Path) -> Result<(), GitError> {
        let Some(path) = self.paths.first() else {
            return Ok(());
        };
        let target = root.join(path);
        if stands(&target)? != self.stood {
            return Err(GitError::Stale);
        }
        let paths: Vec<&str> = self.paths.iter().map(String::as_str).collect();
        let literal = Git::at(root).literal();
        if self.is_committed {
            let restore = ["restore", "--source=HEAD", "--staged", "--worktree", "--"];
            literal.run(&args(&[&restore, &paths]))?;
            return Ok(());
        }
        let forget = ["rm", "--cached", "--force", "--quiet", "--ignore-unmatch"];
        literal.run(&args(&[&forget, &["--", path]]))?;
        remove(&target)
    }

    fn comes_back(&self, root: &Path) -> bool {
        let git = Git::at(root);
        let worktree = applies(&git, &[], &self.patch);
        let index = applies(&git, &["--cached"], &self.unstaged);
        worktree.unwrap_or(false) && index.unwrap_or(false)
    }
}

fn joined<'a>(all: impl Iterator<Item = &'a Leaving> + Clone) -> (Vec<u8>, Vec<u8>) {
    let patch = all.clone().flat_map(|one| one.patch.iter().copied());
    let unstaged = all.flat_map(|one| one.unstaged.iter().copied());
    (patch.collect(), unstaged.collect())
}

fn all_leaving(
    repo: &gix::Repository,
    root: &Path,
    files: &[FileDiff],
) -> Result<Vec<Leaving>, GitError> {
    let mut stood = HashMap::new();
    for file in files {
        if file.kind == ChangeKind::Conflicted {
            return Err(GitError::Conflicted(file.path.clone()));
        }
        let path = repo::relative(&file.path)?;
        stood.insert(path, stands(&root.join(path))?);
    }
    let known = diff::changes_of(repo, |path| stood.contains_key(path))?;
    let leaving = files.iter().map(|file| {
        let current = known.iter().find(|known| known.path == file.path);
        let current = current.filter(|current| same_change(current, file));
        let current = current.ok_or(GitError::Stale)?;
        let stood = stood.get(file.path.as_str()).copied().flatten();
        Leaving::of((repo, root), stood, current)
    });
    leaving.collect()
}

fn put_back(
    (root, git_dir, whole): (&Path, &Path, PathBuf),
    gone: &[Leaving],
    error: GitError,
) -> Box<Stopped> {
    let stay_away = |one: &&Leaving| !one.comes_back(root);
    let mut away: Vec<&Leaving> = gone.iter().rev().filter(stay_away).collect();
    away.reverse();
    if away.is_empty() {
        return error.into();
    }
    let (patch, unstaged) = joined(away.iter().copied());
    let backup = backup::write(git_dir, &patch).unwrap_or(whole);
    Box::new(Stopped {
        error,
        left: Some(Left {
            files: away.len(),
            reverted: Reverted { backup, unstaged },
        }),
    })
}

pub fn discard_file(root: &Path, file: &FileDiff) -> Result<Reverted, GitError> {
    discard_every(root, std::slice::from_ref(file)).map_err(|stopped| stopped.error)
}

pub fn discard_every(root: &Path, files: &[FileDiff]) -> Result<Reverted, Box<Stopped>> {
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git_dir = repo::git_dir(&repo)?;
    let all = all_leaving(&repo, &root, files)?;
    let (patch, unstaged) = joined(all.iter());
    let backup = backup::write(&git_dir, &patch)?;
    for (at, one) in all.iter().enumerate() {
        if let Err(error) = one.goes(&root) {
            if !matches!(error, GitError::Stale) {
                one.comes_back(&root);
            }
            return Err(put_back((&root, &git_dir, backup), &all[..at], error));
        }
    }
    Ok(Reverted { backup, unstaged })
}
