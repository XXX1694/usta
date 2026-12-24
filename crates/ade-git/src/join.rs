mod checked;
mod commit;
pub(crate) mod shift;

use std::path::Path;
use std::time::Duration;

use self::checked::{Checked, has_checks};
use crate::error::GitError;
use crate::foresight::{Foresight, foresee};
use crate::halfway::halfway;
use crate::hidden;
use crate::limit::{Ended, Limit};
use crate::quiet::Quiet;
use crate::repo;
use crate::run::{Git, args, failure};
use crate::undo::Before;

pub(crate) const LIMIT: Duration = Duration::from_secs(10 * 60);
const MERGE: [&str; 7] = [
    "merge",
    "--commit",
    "--no-squash",
    "--no-autostash",
    "--no-overwrite-ignore",
    "--no-edit",
    "--quiet",
];
const MOVES_ON: [&str; 2] = ["--ff-only", "--no-verify-signatures"];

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
    if let Some(begun) = halfway(&repo::open(root)?) {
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
    hidden::refuse_early(root, comes, forwards)?;
    let merged = match foresight {
        Foresight::Conflicts { files, .. } => return Ok(Joined::Conflicts(files)),
        Foresight::Whole(tree) => Some(tree),
        Foresight::Unknown => None,
    };
    let before = Before::seen(&git, theirs, merged)?;
    let quiet = Quiet::around(root, before.theirs(), theirs, before.foretold())?;
    match before.foretold().filter(|_| !forwards) {
        None => {
            let merge = args(&[&MERGE, options, &[theirs]]);
            in_one_command(root, before, quiet, (&merge, limit))
        }
        Some(tree) if has_checks(root)? => {
            let tree = tree.to_owned();
            in_steps(root, before, quiet, (&tree, limit))
        }
        Some(tree) => {
            let message = commit::message(&git, &before)?;
            let made = commit::commit(&git, &before, (tree, &message), limit)?;
            let moves = args(&[&MERGE, &MOVES_ON, &[&made]]);
            in_one_command(root, before, quiet, (&moves, limit))
        }
    }
}

fn in_steps(
    root: &Path,
    before: Before,
    mut quiet: Quiet,
    (tree, limit): (&str, &Limit),
) -> Result<Joined, GitError> {
    let checked = Checked::new(root, (&before, tree), limit)?;
    match checked.is_made(&mut quiet) {
        Ok(()) => {
            checked.is_followed();
            before.arrives(&Git::at(root))
        }
        Err(stopped) => before.restore(root, stopped),
    }
}

fn in_one_command(
    root: &Path,
    before: Before,
    mut quiet: Quiet,
    (merge, limit): (&[&str], &Limit),
) -> Result<Joined, GitError> {
    let git = Git::at(root);
    let is_there = || before.holds_theirs(&git);
    let runs = Git::at(root).with("GIT_REFLOG_ACTION", &before.act());
    let stopped = match runs.output_while(merge, limit, || quiet.lasts(&git, is_there))? {
        Ended::Itself(output) if output.status.success() => return before.arrives(&git),
        Ended::Itself(output) => failure(merge, &output),
        Ended::TooLate => GitError::MergeStopped(limit.length()),
        Ended::Disturbed => GitError::Disturbed,
    };
    before.restore(root, stopped)
}

#[cfg(test)]
mod tests;
