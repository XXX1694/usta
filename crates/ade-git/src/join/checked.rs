use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use super::commit::{commit, message};
use super::shift::shift;
use crate::error::GitError;
use crate::limit::{Ended, Limit};
use crate::quiet::Quiet;
use crate::repo;
use crate::run::{Git, args, failure};
use crate::snag::has_hook;
use crate::undo::{Before, MERGE_HEAD, MERGE_MODE, MERGE_MSG, NEVER_FORWARDS};

const CHECKS: [&str; 3] = ["pre-merge-commit", "prepare-commit-msg", "commit-msg"];
const LOOKS_AGAIN: Duration = Duration::from_millis(20);
const BUSY: Duration = Duration::from_secs(5);

pub(super) fn has_checks(root: &Path) -> Result<bool, GitError> {
    let configured = ["config", "--get-regexp", r"^hook\..*\.event$"];
    Ok(has_hook(root, &CHECKS) || !Git::at(root).output(&configured)?.stdout.is_empty())
}

pub(super) struct Checked<'a> {
    root: &'a Path,
    folder: PathBuf,
    before: &'a Before,
    tree: &'a str,
    limit: &'a Limit,
    begun: Instant,
}

impl<'a> Checked<'a> {
    pub(super) fn new(
        root: &'a Path,
        (before, tree): (&'a Before, &'a str),
        limit: &'a Limit,
    ) -> Result<Self, GitError> {
        Ok(Self {
            root,
            folder: repo::git_dir(&repo::open(root)?)?,
            before,
            tree,
            limit,
            begun: Instant::now(),
        })
    }

    pub(super) fn is_made(&self, quiet: &mut Quiet) -> Result<(), GitError> {
        let git = Git::at(self.root);
        let message = message(&git, self.before)?;
        self.brings(&git)?;
        quiet.has_come();
        self.check(quiet, "pre-merge-commit", &[])?;
        self.begins(&message)?;
        let place = git.text(&["rev-parse", "--git-path", MERGE_MSG])?;
        self.check(quiet, "prepare-commit-msg", &[&place, "merge"])?;
        self.check(quiet, "commit-msg", &[&place])?;
        let written = fs::read(self.folder.join(MERGE_MSG))?;
        let message = git.answer(&["stripspace"], &written)?;
        let message = String::from_utf8_lossy(&message);
        let made = commit(
            &git,
            self.before,
            (self.tree, &message),
            &self.what_is_left(),
        )?;
        self.seals(&git, &made)
    }

    pub(super) fn is_followed(&self) {
        let _ = self.hook(&Git::at(self.root), "post-merge", &["0"], || true);
    }

    fn what_is_left(&self) -> Limit {
        self.limit.since(self.begun)
    }

    fn brings(&self, git: &Git<'_>) -> Result<(), GitError> {
        let head = self.before.head();
        let shifted = shift(git, (head, self.tree), &self.what_is_left())?;
        let refusal = match (shifted.in_the_way, shifted.unwritten) {
            (met, _) if !met.is_empty() => {
                let list = format!("{}\0", met.join("\0"));
                let leaves = ["update-index", "--force-remove", "-z", "--stdin"];
                git.answer(&leaves, list.as_bytes())?;
                GitError::InTheWay(met)
            }
            (_, Some(unwritten)) => unwritten,
            _ => return Ok(()),
        };
        let here = git.text(&["write-tree"])?;
        shift(git, (&here, head), self.limit)?;
        Err(refusal)
    }

    fn check(&self, quiet: &mut Quiet, name: &str, given: &[&str]) -> Result<(), GitError> {
        let git = Git::at(self.root);
        let index = git.text(&["rev-parse", "--git-path", "index"])?;
        let is_there = || self.before.holds_theirs(&git);
        let runs = Git::at(self.root)
            .with("GIT_EDITOR", ":")
            .with("GIT_INDEX_FILE", &index);
        match self.hook(&runs, name, given, || quiet.lasts(&git, is_there))? {
            Ended::Itself(output) if output.status.success() => Ok(()),
            Ended::Itself(output) => Err(failure(&["merge", name], &output)),
            Ended::TooLate => Err(GitError::MergeStopped(self.limit.length())),
            Ended::Disturbed => Err(GitError::Disturbed),
        }
    }

    fn hook(
        &self,
        git: &Git<'_>,
        name: &str,
        given: &[&str],
        is_alone: impl FnMut() -> bool,
    ) -> Result<Ended, GitError> {
        let runs = args(&[&["hook", "run", "--ignore-missing", name, "--"], given]);
        git.output_while(&runs, &self.what_is_left(), is_alone)
    }

    fn begins(&self, message: &str) -> Result<(), GitError> {
        fs::write(self.folder.join(MERGE_MSG), message)?;
        fs::write(self.folder.join(MERGE_MODE), NEVER_FORWARDS)?;
        let begun = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.folder.join(MERGE_HEAD));
        match begun {
            Ok(mut begun) => Ok(writeln!(begun, "{}", self.before.theirs())?),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(GitError::Disturbed),
            Err(error) => Err(error.into()),
        }
    }

    fn seals(&self, git: &Git<'_>, made: &str) -> Result<(), GitError> {
        let _held = Held::take(self.folder.join("index.lock"))?;
        if !self.before.still_waits(git)? {
            return Err(GitError::Disturbed);
        }
        let head = self.before.head();
        let told = format!("{}: Merge made by the 'ort' strategy.", self.before.act());
        git.run(&["update-ref", "ORIG_HEAD", head])?;
        git.run(&["update-ref", "-m", &told, "HEAD", made, head])?;
        git.run(&["merge", "--quit"])?;
        Ok(())
    }
}

struct Held(PathBuf);

impl Held {
    fn take(lock: PathBuf) -> Result<Self, GitError> {
        let begun = Instant::now();
        loop {
            match OpenOptions::new().write(true).create_new(true).open(&lock) {
                Ok(_) => return Ok(Self(lock)),
                Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error.into()),
                Err(_) if begun.elapsed() >= BUSY => return Err(GitError::Disturbed),
                Err(_) => thread::sleep(LOOKS_AGAIN),
            }
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
