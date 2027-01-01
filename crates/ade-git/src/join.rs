pub(crate) mod back;
mod gate;
pub(crate) mod reserve;

use std::path::Path;
use std::time::Duration;

use self::gate::Gate;
use self::reserve::Reserved;
use crate::error::GitError;
use crate::foresight::{Foresight, foresee};
use crate::halfway::halfway;
use crate::hidden;
use crate::leftover::as_a_file_is_stamped_now;
use crate::limit::{Ended, Limit, Watch};
use crate::quiet::Quiet;
use crate::repo;
use crate::run::{Git, args, failure};
use crate::undo::{Before, Meanwhile, gives_back_a_mark};

pub(crate) const LIMIT: Duration = Duration::from_secs(10 * 60);
const MERGE: [&str; 6] = [
    "merge",
    "--commit",
    "--no-squash",
    "--no-autostash",
    "--no-edit",
    "--quiet",
];

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Joined {
    Whole,
    Conflicts(Vec<String>),
}

pub(crate) fn join(
    root: &Path,
    options: &[&str],
    theirs: &str,
    limit: &Limit,
) -> Result<Joined, GitError> {
    let repo = repo::open(root)?;
    gives_back_a_mark(&repo)?;
    if let Some(begun) = halfway(&repo) {
        return Err(GitError::Unfinished(begun));
    }
    let foresight = foresee(&Git::at(root), theirs)?;
    join_foreseen(root, options, theirs, limit, foresight)
}

fn join_foreseen(
    root: &Path,
    options: &[&str],
    theirs: &str,
    limit: &Limit,
    foresight: Foresight,
) -> Result<Joined, GitError> {
    let git = Git::at(root);
    let comes = foresight.tree().unwrap_or(theirs);
    let forwards = !options.contains(&"--no-ff")
        && git.succeeds(&["merge-base", "--is-ancestor", "HEAD", theirs])?;
    let reserved = match foresight {
        Foresight::Whole(_) => Some(Reserved::for_what_comes(root, comes)?),
        _ => None,
    };
    hidden::refuse_early(root, comes, forwards)?;
    let merged = match foresight {
        Foresight::Conflicts { files, .. } => return Ok(Joined::Conflicts(files)),
        Foresight::Whole(tree) => Some(tree),
        Foresight::Unknown => None,
    };
    let before = Before::seen(&git, theirs, merged)?;
    let merge = args(&[&MERGE, options, &[theirs]]);
    let mut quiet = Quiet::around(root, before.theirs(), theirs, before.foretold())?;
    let gate = match before.foretold() {
        Some(_) => Some(Gate::before(root, &before)?),
        None => None,
    };
    if let Some(gate) = &gate {
        quiet.is_told_by(gate.came());
    }
    let runs = match &gate {
        Some(gate) => gate.leads(Git::at(root))?,
        None => Git::at(root),
    };
    let began = as_a_file_is_stamped_now();
    let mut watched = Watched {
        quiet,
        git: &git,
        before: &before,
    };
    let ended = runs.output_while(&merge, limit, &mut watched)?;
    let is_refused = gate.as_ref().is_some_and(Gate::has_refused);
    drop((gate, reserved));
    if !matches!(ended, Ended::Itself(_)) {
        let _ = before.clears_locks(root, began);
    }
    let disturbed = match watched.quiet.leaves_a_stash() {
        true => GitError::DisturbedWhileHidden,
        false => GitError::Disturbed,
    };
    let stopped = match ended {
        Ended::Itself(output) if output.status.success() => return before.arrives(&git),
        Ended::Itself(_) if is_refused => disturbed,
        Ended::Itself(output) => failure(&merge, &output),
        Ended::TooLate => GitError::MergeStopped(limit.length()),
        Ended::Disturbed => disturbed,
    };
    let meanwhile = Meanwhile {
        was_reset_by_another: watched.quiet.was_reset_by_another(),
        log_began_at: watched.quiet.began_at(),
    };
    before.restore(root, stopped, &meanwhile)
}

struct Watched<'a> {
    quiet: Quiet,
    git: &'a Git<'a>,
    before: &'a Before,
}

impl Watch for Watched<'_> {
    fn begins(&mut self, leader: u32) {
        self.quiet.leader = Some(leader);
    }

    fn is_alone(&mut self) -> bool {
        let is_there = || self.before.holds_theirs(self.git);
        let stands_now = || self.before.stands_now(self.git);
        self.quiet.lasts(self.git, is_there, stands_now)
    }

    fn writes(&self) -> bool {
        self.quiet.writes()
    }
}

#[cfg(test)]
mod tests;
