use std::path::Path;

use super::commit::CommitId;
use crate::error::GitError;
use crate::remote;
use crate::repo;
use crate::run::Git;
use crate::snapshot;

pub fn commit_page(root: &Path, id: CommitId) -> Option<String> {
    remote::home_page(root).map(|project| format!("{project}/commit/{id}"))
}

pub fn find_commit(root: &Path, revision: &str) -> Result<CommitId, GitError> {
    let repo = repo::open(root)?;
    let spec = format!("{}^{{commit}}", repo::revision(revision)?);
    Ok(CommitId(repo.rev_parse_single(spec.as_str())?.detach()))
}

pub fn create_branch(root: &Path, name: &str, at: CommitId) -> Result<(), GitError> {
    let name = name.trim();
    repo::revision(name)?;
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git = Git::at(&root);
    let checked = git.output(&["check-ref-format", "--branch", name])?;
    let plain = String::from_utf8_lossy(&checked.stdout);
    if !checked.status.success() || plain.trim_end() != name {
        return Err(GitError::InvalidName(name.to_owned()));
    }
    if snapshot::has_branch(&repo, name)? {
        return Err(GitError::BranchExists(name.to_owned()));
    }
    git.run(&["branch", "--no-track", name, &at.to_string()])?;
    Ok(())
}
