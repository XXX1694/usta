use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gix::bstr::BString;
use gix::diff::index::ChangeRef;
use gix::index::entry::Mode;
use gix::object::tree::EntryKind;
use gix::status::index_worktree::iter::Summary;
use gix::status::tree_index::TrackRenames;
use gix::status::{Item, UntrackedFiles};

use crate::error::GitError;
use crate::repo;

const LOCK: &str = "lock";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
    TypeChanged,
    Untracked,
    Conflicted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStatus {
    pub path: String,
    pub old_path: Option<String>,
    pub staged: Option<ChangeKind>,
    pub unstaged: Option<ChangeKind>,
}

impl FileStatus {
    pub fn is_conflicted(&self) -> bool {
        self.unstaged == Some(ChangeKind::Conflicted) || self.staged == Some(ChangeKind::Conflicted)
    }

    pub fn is_untracked(&self) -> bool {
        self.staged.is_none() && self.unstaged == Some(ChangeKind::Untracked)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Elsewhere {
    pub stash: Option<String>,
    pub head_went: Option<String>,
}

impl Elsewhere {
    pub fn took_nothing_since(&self, seen: &Self) -> bool {
        self.head_went.is_some() && self == seen
    }

    fn after_the_files(root: &Path, before: &Self) -> Self {
        let Ok(repo) = repo::open(root) else {
            return Self::default();
        };
        let after = elsewhere(&repo);
        let git_writes = repo.index_path().with_extension(LOCK).exists();
        match after == *before && !git_writes {
            true => after,
            false => Self {
                head_went: None,
                ..after
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub root: PathBuf,
    pub branch: Option<String>,
    pub head: Option<String>,
    pub committed_at: Option<i64>,
    pub elsewhere: Elsewhere,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<FileStatus>,
}

impl Snapshot {
    pub fn is_clean(&self) -> bool {
        self.files.is_empty()
    }

    pub fn has_conflicts(&self) -> bool {
        self.files.iter().any(FileStatus::is_conflicted)
    }
}

struct Tracking {
    upstream: String,
    ahead: u32,
    behind: u32,
}

pub fn is_repository(path: &Path) -> bool {
    repo::found(path).is_ok()
}

pub fn has_commits(path: &Path) -> bool {
    repo::found(path).is_ok_and(|repo| repo.head().is_ok_and(|head| head.id().is_some()))
}

pub fn look<Files>(
    root: &Path,
    files: impl FnOnce(&Path) -> Result<Files, GitError>,
) -> Result<(Snapshot, Files), GitError> {
    let mut seen = snapshot(root)?;
    let files = files(root)?;
    seen.elsewhere = Elsewhere::after_the_files(root, &seen.elsewhere);
    Ok((seen, files))
}

pub fn snapshot(root: &Path) -> Result<Snapshot, GitError> {
    let repo = repo::open(root)?;
    let head = repo.head()?.id().map(|id| id.detach());
    let tracking = tracking(&repo, head)?;
    Ok(Snapshot {
        root: repo::root(&repo)?,
        branch: repo::branch(&repo)?,
        head: head.map(|id| id.to_hex_with_len(7).to_string()),
        committed_at: head.and_then(|id| committed_at(&repo, id)),
        elsewhere: elsewhere(&repo),
        ahead: tracking.as_ref().map_or(0, |found| found.ahead),
        behind: tracking.as_ref().map_or(0, |found| found.behind),
        upstream: tracking.map(|found| found.upstream),
        files: statuses(&repo)?,
    })
}

fn committed_at(repo: &gix::Repository, id: gix::ObjectId) -> Option<i64> {
    let commit = repo.find_commit(id).ok()?;
    Some(commit.time().ok()?.seconds)
}

fn elsewhere(repo: &gix::Repository) -> Elsewhere {
    let stash = repo.try_find_reference("refs/stash").ok().flatten();
    Elsewhere {
        stash: stash.and_then(|stash| Some(stash.try_id()?.to_string())),
        head_went: last_way_of_head(repo),
    }
}

fn last_way_of_head(repo: &gix::Repository) -> Option<String> {
    let head = repo.head().ok()?;
    let mut log = head.log_iter();
    let mut lines = log.rev().ok()??.filter_map(Result::ok);
    let went = lines.find(|line| line.previous_oid != line.new_oid)?;
    let at = went.signature.time.seconds;
    Some(format!("{} {} {at}", went.previous_oid, went.new_oid))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tip {
    pub branch: Option<String>,
    pub head: String,
    pub is_sent: bool,
}

pub fn tip(root: &Path) -> Result<Option<Tip>, GitError> {
    let repo = repo::open(root)?;
    let Some(head) = repo.head()?.id().map(|id| id.detach()) else {
        return Ok(None);
    };
    let tracking = tracking(&repo, Some(head))?;
    Ok(Some(Tip {
        branch: repo::branch(&repo)?,
        head: head.to_string(),
        is_sent: tracking.is_some_and(|found| found.ahead == 0),
    }))
}

pub fn ahead_of(root: &Path, base: &str) -> Result<u32, GitError> {
    ahead(&repo::open(root)?, base)
}

pub fn default_branch(root: &Path) -> Result<Option<String>, GitError> {
    default_branch_in(&repo::open(root)?)
}

pub(crate) fn default_branch_in(repo: &gix::Repository) -> Result<Option<String>, GitError> {
    if let Some(reference) = repo.try_find_reference("refs/remotes/origin/HEAD")?
        && let gix::refs::TargetRef::Symbolic(target) = reference.target()
        && let Some(name) = repo::text(target.shorten()).strip_prefix("origin/")
    {
        return Ok(Some(name.to_owned()));
    }
    for name in ["main", "master"] {
        if has_branch(repo, name)? {
            return Ok(Some(name.to_owned()));
        }
    }
    Ok(None)
}

pub(crate) fn has_branch(repo: &gix::Repository, name: &str) -> Result<bool, GitError> {
    let full = format!("refs/heads/{name}");
    Ok(repo.try_find_reference(full.as_str())?.is_some())
}

pub fn free_branch(root: &Path, wanted: &str) -> Result<String, GitError> {
    let repo = repo::open(root)?;
    let is_taken = |name: &str| -> Result<bool, GitError> {
        let on_the_server = format!("refs/remotes/origin/{name}");
        let is_known = repo.try_find_reference(on_the_server.as_str())?.is_some();
        Ok(is_known || has_branch(&repo, name)?)
    };
    let has_some_below = |name: &str| -> Result<bool, GitError> {
        let all = repo.references()?;
        for place in ["refs/heads", "refs/remotes/origin"] {
            let below = format!("{place}/{name}/");
            if all.prefixed(below.as_str())?.next().is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let folder_is_a_branch = match wanted.rsplit_once('/') {
        Some((folder, _)) => is_taken(folder)?,
        None => false,
    };
    let stem = match folder_is_a_branch {
        true => wanted.replace('/', "-"),
        false => wanted.to_owned(),
    };
    let mut name = stem.clone();
    let mut next = 2;
    while is_taken(&name)? || has_some_below(&name)? {
        name = format!("{stem}-{next}");
        next += 1;
    }
    Ok(name)
}

pub(crate) fn ahead(repo: &gix::Repository, base: &str) -> Result<u32, GitError> {
    let Some(tip) = repo.head()?.id() else {
        return Ok(0);
    };
    ahead_between(repo, tip.detach(), base)
}

pub(crate) fn ahead_between(
    repo: &gix::Repository,
    tip: gix::ObjectId,
    base: &str,
) -> Result<u32, GitError> {
    let spec = format!("{}^{{commit}}", repo::revision(base)?);
    let base = repo.rev_parse_single(spec.as_str())?.detach();
    Ok(count(repo.ahead_behind_counts(tip, base)?.ahead))
}

pub(crate) fn published(repo: &gix::Repository) -> Result<bool, GitError> {
    let Some(tip) = repo.head()?.id() else {
        return Ok(false);
    };
    let tip = tip.detach();
    let names = [repo::branch(repo)?, default_branch_in(repo)?];
    for name in names.into_iter().flatten() {
        let remote = format!("refs/remotes/origin/{name}");
        if repo.try_find_reference(remote.as_str())?.is_some()
            && ahead_between(repo, tip, &remote)? == 0
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn statuses(repo: &gix::Repository) -> Result<Vec<FileStatus>, GitError> {
    let platform = repo
        .status(gix::progress::Discard)?
        .untracked_files(UntrackedFiles::Files)
        .index_worktree_rewrites(None)
        .tree_index_track_renames(TrackRenames::Given(gix::diff::Rewrites::default()));
    let mut files: BTreeMap<String, FileStatus> = BTreeMap::new();
    for item in platform.into_iter(Vec::<BString>::new())? {
        match item? {
            Item::TreeIndex(change) => {
                let (kind, old_path) = staged(&change);
                let entry = entry(&mut files, repo::text(change.location()));
                entry.staged = Some(kind);
                entry.old_path = old_path;
            }
            Item::IndexWorktree(item) => {
                let Some(summary) = item.summary() else {
                    continue;
                };
                entry(&mut files, repo::text(item.rela_path())).unstaged = Some(unstaged(summary));
            }
        }
    }
    Ok(files.into_values().map(settle).collect())
}

fn tracking(
    repo: &gix::Repository,
    head: Option<gix::ObjectId>,
) -> Result<Option<Tracking>, GitError> {
    let (Some(tip), Some(branch)) = (head, repo.head_ref()?) else {
        return Ok(None);
    };
    let Some(Ok(name)) = branch.remote_tracking_ref_name(gix::remote::Direction::Fetch) else {
        return Ok(None);
    };
    let Some(mut upstream) = repo.try_find_reference(name.as_ref())? else {
        return Ok(None);
    };
    let base = upstream.peel_to_id()?.detach();
    let counts = repo.ahead_behind_counts(tip, base)?;
    Ok(Some(Tracking {
        upstream: repo::text(name.shorten()),
        ahead: count(counts.ahead),
        behind: count(counts.behind),
    }))
}

fn entry(files: &mut BTreeMap<String, FileStatus>, path: String) -> &mut FileStatus {
    files.entry(path.clone()).or_insert(FileStatus {
        path,
        old_path: None,
        staged: None,
        unstaged: None,
    })
}

fn settle(mut file: FileStatus) -> FileStatus {
    if file.is_conflicted() {
        file.staged = None;
        file.unstaged = Some(ChangeKind::Conflicted);
        file.old_path = None;
    }
    file
}

fn staged(change: &gix::diff::index::Change) -> (ChangeKind, Option<String>) {
    match change {
        ChangeRef::Addition { .. } => (ChangeKind::Added, None),
        ChangeRef::Deletion { .. } => (ChangeKind::Deleted, None),
        ChangeRef::Modification {
            previous_entry_mode,
            entry_mode,
            ..
        } if same_type(*previous_entry_mode, *entry_mode) => (ChangeKind::Modified, None),
        ChangeRef::Modification { .. } => (ChangeKind::TypeChanged, None),
        ChangeRef::Rewrite {
            copy: false,
            source_location,
            ..
        } => (
            ChangeKind::Renamed,
            Some(repo::text(source_location.as_ref())),
        ),
        ChangeRef::Rewrite { .. } => (ChangeKind::Added, None),
    }
}

fn unstaged(summary: Summary) -> ChangeKind {
    match summary {
        Summary::Removed => ChangeKind::Deleted,
        Summary::Added => ChangeKind::Untracked,
        Summary::Modified => ChangeKind::Modified,
        Summary::TypeChange => ChangeKind::TypeChanged,
        Summary::Renamed => ChangeKind::Renamed,
        Summary::Copied | Summary::IntentToAdd => ChangeKind::Added,
        Summary::Conflict => ChangeKind::Conflicted,
    }
}

fn same_type(before: Mode, after: Mode) -> bool {
    file_type(before) == file_type(after)
}

fn file_type(mode: Mode) -> Option<EntryKind> {
    mode.to_tree_entry_mode().map(|mode| match mode.kind() {
        EntryKind::BlobExecutable => EntryKind::Blob,
        kind => kind,
    })
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
