use std::fmt;
use std::path::Path;

use gix::state::InProgress;

use crate::repo;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Halfway {
    Merge,
    Rebase,
    CherryPick,
    Revert,
    Bisect,
    Patches,
}

impl fmt::Display for Halfway {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Halfway::Merge => "merge",
            Halfway::Rebase => "rebase",
            Halfway::CherryPick => "cherry-pick",
            Halfway::Revert => "revert",
            Halfway::Bisect => "bisect",
            Halfway::Patches => "row of patches",
        })
    }
}

pub fn under_way(root: &Path) -> Option<Halfway> {
    halfway(&repo::open(root).ok()?)
}

pub(crate) fn halfway(repo: &gix::Repository) -> Option<Halfway> {
    repo.state().map(|begun| match begun {
        InProgress::Merge => Halfway::Merge,
        InProgress::CherryPick | InProgress::CherryPickSequence => Halfway::CherryPick,
        InProgress::Revert | InProgress::RevertSequence => Halfway::Revert,
        InProgress::Bisect => Halfway::Bisect,
        InProgress::ApplyMailbox | InProgress::ApplyMailboxRebase => Halfway::Patches,
        InProgress::Rebase | InProgress::RebaseInteractive => Halfway::Rebase,
    })
}
