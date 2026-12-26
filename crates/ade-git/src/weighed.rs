use std::collections::BTreeSet;
use std::path::Path;

use crate::diff::{self, FileDiff, Side};
use crate::error::GitError;
use crate::hunk::LineKind;
use crate::recycle::loose_files;
use crate::repo;
use crate::run::{Git, args};
use crate::snapshot::{self, ChangeKind, FileStatus};

const COMPARE: [&str; 6] = [
    "diff",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
    "--no-color",
    "-z",
];
const NEW: &str = "A";
const HOOKS: &str = ".claude/settings.local.json";
const CONFIG: &str = ".ade/config.toml";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weighed {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    pub was_there: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadNow {
    pub commit: String,
    pub branch: Option<String>,
    pub not_committed: usize,
}

pub fn head_now(root: &Path) -> Result<Option<HeadNow>, GitError> {
    let repo = repo::open(root)?;
    let Some(commit) = repo.head()?.id().map(|id| id.detach().to_hex().to_string()) else {
        return Ok(None);
    };
    let files = snapshot::statuses(&repo)?;
    Ok(Some(HeadNow {
        commit,
        branch: repo::branch(&repo)?,
        not_committed: files.iter().filter(|file| is_work(file)).count(),
    }))
}

fn is_work(file: &FileStatus) -> bool {
    let is_of_usta = file.path == CONFIG && file.is_untracked();
    file.path != HOOKS && !is_of_usta
}

fn listed(bytes: &[u8]) -> impl Iterator<Item = String> {
    let parts = bytes.split(|byte| *byte == 0);
    let parts = parts.filter(|part| !part.is_empty());
    parts.map(|part| String::from_utf8_lossy(part).into_owned())
}

fn is_new_since(git: &Git<'_>, base: &str) -> Result<BTreeSet<String>, GitError> {
    let told = git.run(&args(&[&COMPARE, &["--name-status", base, "--"]]))?;
    let mut parts = listed(&told);
    let mut new = BTreeSet::new();
    while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
        if status == NEW {
            new.insert(path);
        }
    }
    Ok(new)
}

pub fn weighed_since(root: &Path, base: &str) -> Result<Vec<Weighed>, GitError> {
    let base = repo::revision(base)?;
    let git = Git::at(root);
    let new = is_new_since(&git, base)?;
    let told = git.run(&args(&[&COMPARE, &["--numstat", base, "--"]]))?;
    let mut weighed: Vec<Weighed> = listed(&told)
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let added = parts.next()?.trim().parse().unwrap_or_default();
            let removed = parts.next()?.parse().unwrap_or_default();
            let path = parts.next()?.to_owned();
            Some(Weighed {
                was_there: !new.contains(&path),
                path,
                added,
                removed,
            })
        })
        .collect();
    for path in loose_files(root)? {
        let side = diff::on_disk(&root.join(&path))?;
        let made = diff::compared(path, ChangeKind::Untracked, &Side::Missing, &side);
        weighed.push(Weighed {
            path: made.path,
            added: made.added,
            removed: 0,
            was_there: false,
        });
    }
    weighed.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(weighed)
}

fn kind_between(old: &Side, new: &Side) -> ChangeKind {
    match (old, new) {
        (Side::Missing, _) => ChangeKind::Added,
        (_, Side::Missing) => ChangeKind::Deleted,
        _ => ChangeKind::Modified,
    }
}

fn is_the_same(one: &Path, other: &Path) -> bool {
    match (std::fs::read(one), std::fs::read(other)) {
        (Ok(one), Ok(other)) => one == other,
        _ => false,
    }
}

pub fn between(one: &Path, other: &Path, base: &str) -> Result<Vec<FileDiff>, GitError> {
    let mut paths = BTreeSet::new();
    for root in [one, other] {
        paths.extend(weighed_since(root, base)?.into_iter().map(|it| it.path));
    }
    let mut diffs = Vec::new();
    for path in paths {
        let (before, after) = (one.join(&path), other.join(&path));
        let (old, new) = (diff::on_disk(&before)?, diff::on_disk(&after)?);
        let is_gone = matches!((&old, &new), (Side::Missing, Side::Missing));
        if is_gone || is_the_same(&before, &after) {
            continue;
        }
        let kind = kind_between(&old, &new);
        let found = diff::compared(path, kind, &old, &new);
        let has_lines =
            |hunk: &crate::hunk::Hunk| hunk.lines.iter().any(|line| line.kind != LineKind::Context);
        if found.binary || found.too_large || found.hunks.iter().any(has_lines) {
            diffs.push(found);
        }
    }
    Ok(diffs)
}
