use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::GitError;
use crate::hunk::{self, Hunk, LineKind};
use crate::repo;
use crate::snapshot::{self, ChangeKind, FileStatus};

const BINARY_PROBE: usize = 8000;
pub(crate) const LARGEST: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub old_path: Option<String>,
    pub kind: ChangeKind,
    pub staged: bool,
    pub added: u32,
    pub removed: u32,
    pub binary: bool,
    pub too_large: bool,
    pub not_here: bool,
    pub stamp: Option<Stamp>,
    pub hunks: Vec<Hunk>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    bytes: u64,
    modified: Option<SystemTime>,
}

impl Stamp {
    pub(crate) fn of(path: &Path) -> Option<Self> {
        let meta = fs::symlink_metadata(path).ok()?;
        Some(Self {
            bytes: meta.len(),
            modified: meta.modified().ok(),
        })
    }

    pub(crate) fn bytes(self) -> u64 {
        self.bytes
    }
}

pub(crate) enum Side {
    Missing,
    Text(String),
    Binary,
    TooLarge,
    NotHere,
    Opaque,
}

pub(crate) struct Reader<'repo> {
    repo: &'repo gix::Repository,
    root: PathBuf,
    tree: Option<gix::Tree<'repo>>,
}

pub fn changes(root: &Path) -> Result<Vec<FileDiff>, GitError> {
    let repo = repo::open(root)?;
    let reader = Reader::new(&repo)?;
    snapshot::statuses(&repo)?
        .into_iter()
        .map(|status| reader.diff(status))
        .collect()
}

pub(crate) fn changes_of(
    repo: &gix::Repository,
    is_asked: impl Fn(&str) -> bool,
) -> Result<Vec<FileDiff>, GitError> {
    let reader = Reader::new(repo)?;
    snapshot::statuses(repo)?
        .into_iter()
        .filter(|status| is_asked(&status.path))
        .map(|status| reader.diff(status))
        .collect()
}

pub(crate) fn is_committed(repo: &gix::Repository, path: &str) -> Result<bool, GitError> {
    let reader = Reader::new(repo)?;
    Ok(!matches!(reader.committed(path)?, Side::Missing))
}

impl<'repo> Reader<'repo> {
    pub(crate) fn new(repo: &'repo gix::Repository) -> Result<Self, GitError> {
        let tree = if repo::is_unborn(repo)? {
            None
        } else {
            Some(repo.head_commit()?.tree()?)
        };
        Ok(Reader {
            repo,
            root: repo::root(repo)?,
            tree,
        })
    }

    fn diff(&self, status: FileStatus) -> Result<FileDiff, GitError> {
        let old = self.committed(status.old_path.as_deref().unwrap_or(&status.path))?;
        let new = self.working(&status.path)?;
        let kind = kind(&status, &old, &new);
        let has_words = |side: &Side| matches!(side, Side::Text(_) | Side::Missing);
        let tells = kind != ChangeKind::TypeChanged && has_words(&old) && has_words(&new);
        let stamp = match tells {
            true => None,
            false => Stamp::of(&self.root.join(&status.path)),
        };
        Ok(FileDiff {
            stamp,
            staged: status.staged.is_some() && status.unstaged.is_none(),
            old_path: status.old_path,
            ..compared(status.path, kind, &old, &new)
        })
    }

    pub(crate) fn committed(&self, path: &str) -> Result<Side, GitError> {
        let Some(tree) = &self.tree else {
            return Ok(Side::Missing);
        };
        let Some(entry) = tree.lookup_entry_by_path(path)? else {
            return Ok(Side::Missing);
        };
        stored(self.repo, entry.mode(), entry.object_id())
    }

    pub(crate) fn committed_bytes(
        &self,
        path: &str,
        at_most: u64,
    ) -> Result<Option<Vec<u8>>, GitError> {
        let Some(tree) = &self.tree else {
            return Ok(None);
        };
        let entry = tree.lookup_entry_by_path(path)?;
        let Some(entry) = entry.filter(|entry| entry.mode().is_blob()) else {
            return Ok(None);
        };
        let id = entry.object_id();
        if self.repo.find_header(id)?.size() > at_most {
            return Ok(None);
        }
        Ok(Some(self.repo.find_blob(id)?.take_data()))
    }

    fn working(&self, path: &str) -> Result<Side, GitError> {
        on_disk(&self.root.join(path))
    }
}

pub(crate) fn on_disk(full: &Path) -> Result<Side, GitError> {
    let meta = match fs::symlink_metadata(full) {
        Ok(meta) => meta,
        Err(error) if is_absent(&error) => return Ok(Side::Missing),
        Err(error) => return Err(error.into()),
    };
    if meta.is_symlink() {
        let target = fs::read_link(full)?;
        return Ok(classify(target.into_os_string().into_encoded_bytes()));
    }
    if !meta.is_file() {
        return Ok(Side::Opaque);
    }
    if meta.len() > LARGEST {
        return Ok(Side::TooLarge);
    }
    match fs::read(full) {
        Ok(bytes) => Ok(classify(bytes)),
        Err(error) if is_absent(&error) => Ok(Side::Missing),
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn stored(
    repo: &gix::Repository,
    mode: gix::object::tree::EntryMode,
    id: gix::ObjectId,
) -> Result<Side, GitError> {
    if mode.is_commit() {
        return Ok(Side::Opaque);
    }
    if !mode.is_blob_or_symlink() {
        return Ok(Side::Missing);
    }
    let header = match repo.try_find_header(id)? {
        Some(header) => header,
        None if repo::is_partial(repo) => return Ok(Side::NotHere),
        None => repo.find_header(id)?,
    };
    if header.size() > LARGEST {
        return Ok(Side::TooLarge);
    }
    Ok(classify(repo.find_blob(id)?.take_data()))
}

pub(crate) fn compared(path: String, kind: ChangeKind, old: &Side, new: &Side) -> FileDiff {
    let hunks = match (old, new) {
        _ if kind == ChangeKind::TypeChanged => Vec::new(),
        (Side::Text(before), Side::Text(after)) => hunk::hunks(before, after),
        (Side::Missing, Side::Text(after)) => hunk::hunks("", after),
        (Side::Text(before), Side::Missing) => hunk::hunks(before, ""),
        _ => Vec::new(),
    };
    FileDiff {
        path,
        old_path: None,
        kind,
        staged: false,
        added: count(&hunks, LineKind::Added),
        removed: count(&hunks, LineKind::Removed),
        binary: matches!(old, Side::Binary) || matches!(new, Side::Binary),
        too_large: matches!(old, Side::TooLarge) || matches!(new, Side::TooLarge),
        not_here: matches!(old, Side::NotHere) || matches!(new, Side::NotHere),
        stamp: None,
        hunks,
    }
}

fn kind(status: &FileStatus, old: &Side, new: &Side) -> ChangeKind {
    let type_changed = [status.staged, status.unstaged].contains(&Some(ChangeKind::TypeChanged));
    if status.is_conflicted() {
        ChangeKind::Conflicted
    } else if matches!(new, Side::Missing) {
        ChangeKind::Deleted
    } else if matches!(old, Side::Missing) && status.is_untracked() {
        ChangeKind::Untracked
    } else if matches!(old, Side::Missing) {
        ChangeKind::Added
    } else if status.staged == Some(ChangeKind::Renamed) {
        ChangeKind::Renamed
    } else if type_changed {
        ChangeKind::TypeChanged
    } else {
        ChangeKind::Modified
    }
}

pub(crate) fn classify(bytes: Vec<u8>) -> Side {
    let probe = &bytes[..bytes.len().min(BINARY_PROBE)];
    if probe.contains(&0) {
        return Side::Binary;
    }
    String::from_utf8(bytes).map_or(Side::Binary, Side::Text)
}

fn count(hunks: &[Hunk], kind: LineKind) -> u32 {
    let lines = hunks
        .iter()
        .flat_map(|hunk| &hunk.lines)
        .filter(|line| line.kind == kind)
        .count();
    u32::try_from(lines).unwrap_or(u32::MAX)
}

fn is_absent(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}
