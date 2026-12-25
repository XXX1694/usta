use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::actions::{COMMIT_LIMIT, has_staged_changes, make};
use crate::diff::{self, FileDiff, Stamp};
use crate::error::GitError;
use crate::foresight::names_in;
use crate::limit::Limit;
use crate::private::is_private;
use crate::repo;
use crate::run::{Git, args};
use crate::snapshot::{self, ChangeKind, FileStatus};

const AT_ONCE: usize = 200;
const STAGE: [&str; 3] = ["add", "-A", "--"];
const UNSTAGE: [&str; 3] = ["reset", "--quiet", "--"];
const STAGED: [&str; 5] = ["diff", "--cached", "--no-renames", "--name-only", "-z"];

#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub files: &'a [FileDiff],
    pub statuses: &'a [FileStatus],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Committed {
    pub commit: String,
    pub left_out: Vec<String>,
    pub secrets: Vec<String>,
}

pub fn is_a_secret(file: &FileDiff) -> bool {
    file.kind != ChangeKind::Deleted && is_private(&file.path)
}

pub fn commit_seen(root: &Path, message: &str, seen: Seen<'_>) -> Result<Committed, GitError> {
    commit_seen_within(root, message, seen, &Limit::of(COMMIT_LIMIT))
}

pub(crate) fn commit_seen_within(
    root: &Path,
    message: &str,
    seen: Seen<'_>,
    limit: &Limit,
) -> Result<Committed, GitError> {
    if message.trim().is_empty() {
        return Err(GitError::EmptyMessage);
    }
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git = Git::at(&root).literal();
    git.differences(&["update-index", "--refresh", "--force-write-index"])?;
    if has_staged_changes(&git)? {
        let came = staged_unseen(&repo, &root, seen)?;
        if !came.is_empty() {
            return Err(GitError::ChangedMeanwhile(came));
        }
        return Ok(Committed {
            commit: make(&Git::at(&root), message, limit)?,
            left_out: Vec::new(),
            secrets: Vec::new(),
        });
    }
    let index = Index(&git);
    let Taken {
        paths,
        left_out,
        secrets,
    } = index.take(&root, seen.files)?;
    match make(&Git::at(&root), message, limit) {
        Ok(commit) => Ok(Committed {
            commit,
            left_out,
            secrets,
        }),
        Err(error) => {
            index.gives_back(&paths);
            Err(error)
        }
    }
}

struct Taken {
    paths: Vec<String>,
    left_out: Vec<String>,
    secrets: Vec<String>,
}

struct Index<'a>(&'a Git<'a>);

impl Index<'_> {
    fn take(&self, root: &Path, seen: &[FileDiff]) -> Result<Taken, GitError> {
        let seen: HashMap<&str, &FileDiff> =
            seen.iter().map(|file| (file.path.as_str(), file)).collect();
        let before: HashMap<&str, Option<Stamp>> = seen
            .keys()
            .map(|path| (*path, Stamp::of(&root.join(path))))
            .collect();
        let (same, other): (Vec<FileDiff>, Vec<FileDiff>) = diff::changes(root)?
            .into_iter()
            .partition(|file| seen.get(file.path.as_str()) == Some(&file));
        let named = |files: Vec<FileDiff>| files.into_iter().map(|file| file.path);
        let (hidden, same): (Vec<FileDiff>, Vec<FileDiff>) =
            same.into_iter().partition(is_a_secret);
        let secrets: Vec<String> = named(hidden).collect();
        let mut left_out: Vec<String> = named(other).collect();
        if same.is_empty() {
            return Err(nothing_of(left_out));
        }
        let stands =
            |path: &String| before.get(path.as_str()) == Some(&Stamp::of(&root.join(path)));
        let same: Vec<String> = named(same).collect();
        if let Err(error) = self.all(&STAGE, &same) {
            self.gives_back(&same);
            return Err(error);
        }
        let (paths, moved): (Vec<String>, Vec<String>) = same.into_iter().partition(stands);
        self.all(&UNSTAGE, &moved)?;
        left_out.extend(moved);
        let mine: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let staged = names_in(&self.0.run(&STAGED)?);
        let is_empty = staged.is_empty();
        let strays: Vec<String> = staged
            .into_iter()
            .filter(|path| !mine.contains(path.as_str()))
            .collect();
        if is_empty || !strays.is_empty() {
            self.gives_back(&paths);
            left_out.extend(strays);
            return Err(nothing_of(left_out));
        }
        Ok(Taken {
            paths,
            left_out,
            secrets,
        })
    }

    fn all(&self, act: &[&str], paths: &[String]) -> Result<(), GitError> {
        for some in paths.chunks(AT_ONCE) {
            self.0.run(&args(&[act, &names(some)]))?;
        }
        Ok(())
    }

    fn gives_back(&self, paths: &[String]) {
        self.all(&UNSTAGE, paths).ok();
    }
}

fn names(paths: &[String]) -> Vec<&str> {
    paths.iter().map(String::as_str).collect()
}

fn nothing_of(left_out: Vec<String>) -> GitError {
    match left_out.is_empty() {
        true => GitError::NothingToCommit,
        false => GitError::ChangedMeanwhile(left_out),
    }
}

fn staged_unseen(
    repo: &gix::Repository,
    root: &Path,
    seen: Seen<'_>,
) -> Result<Vec<String>, GitError> {
    let mut now: HashMap<String, FileDiff> = diff::changes(root)?
        .into_iter()
        .map(|file| (file.path.clone(), file))
        .collect();
    let is_seen = |file: &FileStatus, now: Option<FileDiff>| {
        let shown = seen.files.iter().find(|shown| shown.path == file.path);
        seen.statuses.contains(file) && now.as_ref() == shown
    };
    let came = snapshot::statuses(repo)?.into_iter().filter(|file| {
        let is_staged = file.staged.is_some() && !file.is_conflicted();
        is_staged && !is_seen(file, now.remove(&file.path))
    });
    Ok(came.map(|file| file.path).collect())
}
