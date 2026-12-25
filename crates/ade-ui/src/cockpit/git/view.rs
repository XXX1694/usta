use std::path::Path;
use std::sync::Arc;

use ade_core::DiffStat;
use ade_core::forge::Repo;
use ade_git::{FileDiff, FileStatus, GitError, Halfway, Merging, Seen, Snapshot};
use ade_words as say;

use crate::commits::Server;

const DETACHED: &str = "detached";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Review {
    Conflicts,
    Uncommitted,
    ReadyToMerge,
    Clean,
}

impl Review {
    pub fn label(self) -> &'static str {
        match self {
            Review::Conflicts => say::cockpit::conflicts(),
            Review::Uncommitted => say::cockpit::uncommitted(),
            Review::ReadyToMerge => say::cockpit::ready_to_merge(),
            Review::Clean => say::cockpit::nothing_to_merge(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitView {
    pub snapshot: Snapshot,
    pub files: Vec<FileDiff>,
    pub base: Option<String>,
    pub unmerged: u32,
    pub remote: bool,
    pub server: Option<&'static str>,
    pub repo: Option<Repo>,
    pub under_way: Option<Halfway>,
    pub merging: Option<Arc<Merging>>,
}

impl GitView {
    pub(super) fn read(root: &Path) -> Result<Self, GitError> {
        let snapshot = ade_git::snapshot(root)?;
        let files = ade_git::changes(root)?;
        let base = ade_git::default_branch(root)?;
        let unmerged = match &base {
            Some(base) if snapshot.head.is_some() && snapshot.branch.as_ref() != Some(base) => {
                ade_git::ahead_of(root, base).unwrap_or_default()
            }
            _ => 0,
        };
        let address = ade_git::origin_address(root);
        Ok(Self {
            snapshot,
            files,
            base,
            unmerged,
            remote: ade_git::has_origin(root).unwrap_or_default(),
            server: address.as_deref().and_then(|at| Server::at(at).name()),
            repo: address.as_deref().and_then(Repo::at),
            under_way: ade_git::under_way(root),
            merging: ade_git::merging(root).unwrap_or_default().map(Arc::new),
        })
    }

    pub fn branch_label(&self) -> String {
        self.snapshot
            .branch
            .clone()
            .or_else(|| self.snapshot.head.clone())
            .unwrap_or_else(|| DETACHED.to_owned())
    }

    pub(in crate::cockpit) fn as_listed(&self) -> Seen<'_> {
        Seen {
            files: &self.files,
            statuses: &self.snapshot.files,
        }
    }

    pub fn private_file(&self) -> Option<&str> {
        let mut files = self.files.iter();
        let found = files.find(|file| ade_git::is_a_secret(file))?;
        Some(found.path.as_str())
    }

    pub fn staged(&self) -> impl Iterator<Item = &FileStatus> {
        let statuses = self.snapshot.files.iter();
        statuses.filter(|file| file.staged.is_some())
    }

    pub fn has_a_commit(&self) -> bool {
        let mut files = self.files.iter();
        self.staged().next().is_some() || files.any(|file| !ade_git::is_a_secret(file))
    }

    pub fn on_base(&self) -> bool {
        self.base.is_some() && self.snapshot.branch == self.base
    }

    pub fn stat(&self) -> DiffStat {
        let sum = |count: fn(&FileDiff) -> u32| {
            self.files
                .iter()
                .fold(0u32, |total, file| total.saturating_add(count(file)))
        };
        DiffStat {
            added: sum(|file| file.added),
            removed: sum(|file| file.removed),
            files: u32::try_from(self.files.len()).unwrap_or(u32::MAX),
        }
    }

    pub fn review(&self) -> Review {
        if self.snapshot.has_conflicts() {
            Review::Conflicts
        } else if !self.files.is_empty() {
            Review::Uncommitted
        } else if self.unmerged > 0 {
            Review::ReadyToMerge
        } else {
            Review::Clean
        }
    }
}
