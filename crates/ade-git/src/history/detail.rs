use std::path::Path;

use chrono::{DateTime, Utc};
use gix::bstr::BStr;
use gix::object::tree::EntryMode;
use gix::object::tree::diff::ChangeDetached;

use super::commit::CommitId;
use crate::diff::{FileDiff, Side, compared, stored};
use crate::error::GitError;
use crate::repo;
use crate::snapshot::ChangeKind;

const MOST_FILES: usize = 300;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitDetail {
    pub id: CommitId,
    pub parents: Vec<CommitId>,
    pub subject: String,
    pub body: String,
    pub author: String,
    pub email: String,
    pub at: DateTime<Utc>,
    pub files: Vec<FileDiff>,
    pub left_out: usize,
}

struct Changed {
    path: String,
    old_path: Option<String>,
    kind: ChangeKind,
    before: Option<(EntryMode, gix::ObjectId)>,
    after: Option<(EntryMode, gix::ObjectId)>,
}

pub fn commit_detail(root: &Path, id: CommitId) -> Result<CommitDetail, GitError> {
    let repo = repo::open(root)?;
    let commit = repo.find_commit(id.0)?;
    let read = commit.decode()?;
    let author = read.author()?;
    let message = read.message();
    let written = |bytes: &BStr| repo::written_in(bytes, read.encoding);
    let mut changed = changed(&repo, &commit)?;
    let left_out = changed.len().saturating_sub(MOST_FILES);
    changed.truncate(MOST_FILES);
    Ok(CommitDetail {
        id,
        parents: read.parents().map(CommitId).collect(),
        subject: written(message.summary().as_ref()),
        body: message
            .body
            .map(|body| written(body).trim().to_owned())
            .unwrap_or_default(),
        author: written(author.name),
        email: written(author.email),
        at: DateTime::from_timestamp(read.committer()?.seconds(), 0).unwrap_or_default(),
        files: changed
            .into_iter()
            .map(|file| file.compared(&repo))
            .collect::<Result<_, _>>()?,
        left_out,
    })
}

fn changed(repo: &gix::Repository, commit: &gix::Commit<'_>) -> Result<Vec<Changed>, GitError> {
    let first = commit.parent_ids().next().map(|parent| parent.detach());
    let before = match first {
        Some(parent) => match repo.try_find_object(parent)? {
            Some(parent) => Some(parent.into_commit().tree()?),
            None => None,
        },
        None => None,
    };
    let after = commit.tree()?;
    let moves = gix::diff::Rewrites::default();
    let unread = gix::diff::Rewrites {
        percentage: None,
        ..moves
    };
    let with = |moves| gix::diff::Options::default().with_rewrites(Some(moves));
    let found = match repo.diff_tree_to_tree(before.as_ref(), &after, with(moves)) {
        Ok(found) => found,
        Err(_) => repo.diff_tree_to_tree(before.as_ref(), &after, with(unread))?,
    };
    let mut files: Vec<Changed> = found.into_iter().filter_map(Changed::of).collect();
    files.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(files)
}

impl Changed {
    fn of(change: ChangeDetached) -> Option<Self> {
        let file = match change {
            ChangeDetached::Addition {
                location,
                entry_mode,
                id,
                ..
            } => Self {
                path: repo::text(location.as_ref()),
                old_path: None,
                kind: ChangeKind::Added,
                before: None,
                after: Some((entry_mode, id)),
            },
            ChangeDetached::Deletion {
                location,
                entry_mode,
                id,
                ..
            } => Self {
                path: repo::text(location.as_ref()),
                old_path: None,
                kind: ChangeKind::Deleted,
                before: Some((entry_mode, id)),
                after: None,
            },
            ChangeDetached::Modification {
                location,
                previous_entry_mode,
                previous_id,
                entry_mode,
                id,
            } => Self {
                path: repo::text(location.as_ref()),
                old_path: None,
                kind: match previous_entry_mode.is_link() == entry_mode.is_link() {
                    true => ChangeKind::Modified,
                    false => ChangeKind::TypeChanged,
                },
                before: Some((previous_entry_mode, previous_id)),
                after: Some((entry_mode, id)),
            },
            ChangeDetached::Rewrite {
                source_location,
                source_entry_mode,
                source_id,
                entry_mode,
                id,
                location,
                copy,
                ..
            } => Self {
                path: repo::text(location.as_ref()),
                old_path: (!copy).then(|| repo::text(source_location.as_ref())),
                kind: match copy {
                    true => ChangeKind::Added,
                    false => ChangeKind::Renamed,
                },
                before: (!copy).then_some((source_entry_mode, source_id)),
                after: Some((entry_mode, id)),
            },
        };
        let is_folder =
            |side: Option<(EntryMode, gix::ObjectId)>| side.is_some_and(|(mode, _)| mode.is_tree());
        (!is_folder(file.before) && !is_folder(file.after)).then_some(file)
    }

    fn compared(self, repo: &gix::Repository) -> Result<FileDiff, GitError> {
        let side = |side: Option<(EntryMode, gix::ObjectId)>| match side {
            Some((mode, id)) => stored(repo, mode, id),
            None => Ok(Side::Missing),
        };
        let (before, after) = (side(self.before)?, side(self.after)?);
        Ok(FileDiff {
            old_path: self.old_path,
            ..compared(self.path, self.kind, &before, &after)
        })
    }
}
