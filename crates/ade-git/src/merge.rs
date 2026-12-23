use crate::actions;
use crate::error::{GitError, NotReady};
use crate::pool::Pool;
use crate::repo;
use crate::run::{self, Git};
use crate::snapshot;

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
        self.check_main(&main, into)?;
        if snapshot::ahead(&slot, &format!("refs/heads/{into}"))? == 0 {
            return Ok(MergeOutcome::UpToDate);
        }
        let merge = ["merge", "--no-ff", "--no-edit", "--quiet", branch.as_str()];
        let output = main.output(&merge)?;
        if output.status.success() {
            return Ok(MergeOutcome::Merged {
                commit: actions::short_head(&main)?,
            });
        }
        let conflicts = conflicts_of(&main)?;
        abandon(&main)?;
        if conflicts.is_empty() {
            Err(run::failure(&merge, &output))
        } else {
            Ok(MergeOutcome::Conflicts(conflicts))
        }
    }

    fn check_main(&self, main: &Git<'_>, into: &str) -> Result<(), GitError> {
        let repo = repo::open(&self.repo)?;
        let reason = match repo::branch(&repo)? {
            None => Some(NotReady::Detached),
            Some(current) if current != into => Some(NotReady::OnAnotherBranch {
                current,
                into: into.to_owned(),
            }),
            Some(_) if is_merging(main)? => Some(NotReady::Merging),
            Some(_) => snapshot::statuses(&repo)?
                .iter()
                .any(|file| !file.is_untracked())
                .then_some(NotReady::Uncommitted),
        };
        reason.map_or(Ok(()), |reason| Err(GitError::MainNotReady(reason)))
    }
}

pub(crate) fn conflicts_of(git: &Git<'_>) -> Result<Vec<String>, GitError> {
    let listing = git.run(&["diff", "--name-only", "--diff-filter=U", "-z"])?;
    Ok(listing
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect())
}

pub(crate) fn abandon(git: &Git<'_>) -> Result<(), GitError> {
    if is_merging(git)? {
        git.run(&["merge", "--abort"])?;
    }
    Ok(())
}

fn is_merging(git: &Git<'_>) -> Result<bool, GitError> {
    git.succeeds(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"])
}
