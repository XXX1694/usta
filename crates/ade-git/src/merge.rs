use crate::actions;
use crate::error::{GitError, NotReady};
use crate::halfway::halfway;
use crate::join::{Joined, LIMIT, join};
use crate::limit::Limit;
use crate::pool::Pool;
use crate::repo;
use crate::run::Git;
use crate::snapshot;
use crate::undo::gives_back_a_mark;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    Merged { commit: String },
    UpToDate,
    Conflicts(Vec<String>),
}

impl Pool {
    pub fn merge(&self, index: u8, into: &str) -> Result<MergeOutcome, GitError> {
        let _guard = self.lock()?;
        let path = self.existing(index)?;
        let slot = self.linked(&path).ok_or(GitError::NoSuchSlot(index))?;
        if !snapshot::statuses(&slot)?.is_empty() {
            return Err(GitError::SlotDirty);
        }
        let branch = repo::branch(&slot)?.ok_or(GitError::Detached)?;
        repo::revision(&branch)?;
        let main = Git::at(&self.repo);
        self.check_main(into)?;
        if snapshot::ahead(&slot, &format!("refs/heads/{into}"))? == 0 {
            return Ok(MergeOutcome::UpToDate);
        }
        match join(&self.repo, &["--no-ff"], &branch, &Limit::of(LIMIT))? {
            Joined::Whole => Ok(MergeOutcome::Merged {
                commit: actions::short_head(&main)?,
            }),
            Joined::Conflicts(files) => Ok(MergeOutcome::Conflicts(files)),
        }
    }

    fn check_main(&self, into: &str) -> Result<(), GitError> {
        let repo = repo::open(&self.repo)?;
        gives_back_a_mark(&repo)?;
        if let Some(begun) = halfway(&repo) {
            return Err(GitError::MainNotReady(NotReady::Unfinished(begun)));
        }
        let reason = match repo::branch(&repo)? {
            None => Some(NotReady::Detached),
            Some(current) if current != into => Some(NotReady::OnAnotherBranch {
                current,
                into: into.to_owned(),
            }),
            Some(_) => snapshot::statuses(&repo)?
                .iter()
                .any(|file| !file.is_untracked())
                .then_some(NotReady::Uncommitted),
        };
        reason.map_or(Ok(()), |reason| Err(GitError::MainNotReady(reason)))
    }
}
