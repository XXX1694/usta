use std::fs;
use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

pub(crate) struct Quiet {
    lock: PathBuf,
    merge_head: PathBuf,
    head: PathBuf,
    moves: PathBuf,
    theirs: String,
    stood_at: (Vec<u8>, Option<u64>),
    has_begun: bool,
    is_done: bool,
}

impl Quiet {
    pub(crate) fn around(root: &Path, theirs: &str) -> Result<Self, GitError> {
        let folder = repo::git_dir(&repo::open(root)?)?;
        let mut quiet = Self {
            lock: folder.join("index.lock"),
            merge_head: folder.join("MERGE_HEAD"),
            head: folder.join("HEAD"),
            moves: folder.join("logs/HEAD"),
            theirs: theirs.to_owned(),
            stood_at: Default::default(),
            has_begun: false,
            is_done: false,
        };
        quiet.stood_at = quiet.stands_at();
        Ok(quiet)
    }

    fn stands_at(&self) -> (Vec<u8>, Option<u64>) {
        let moves = fs::metadata(&self.moves).ok().map(|found| found.len());
        (fs::read(&self.head).unwrap_or_default(), moves)
    }

    fn has_arrived(&mut self, git: &Git<'_>) -> bool {
        let ours = ["merge-base", "--is-ancestor", &self.theirs, "HEAD"];
        self.is_done = git.succeeds(&ours).unwrap_or(false);
        self.is_done
    }

    pub(crate) fn lasts(&mut self, git: &Git<'_>) -> bool {
        if self.is_done || self.lock.exists() {
            return true;
        }
        let merging = fs::read_to_string(&self.merge_head).ok();
        if self.stands_at() != self.stood_at {
            return self.has_arrived(git);
        }
        match merging.as_deref().map(str::trim) {
            Some(merging) if merging == self.theirs => {
                self.has_begun = true;
                true
            }
            Some("") => true,
            Some(_) => false,
            None => !self.has_begun || self.has_arrived(git),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::isolate;

    const THEIRS: &str = "1111111111111111111111111111111111111111";
    const HIS: &str = "2222222222222222222222222222222222222222";

    fn folder() -> tempfile::TempDir {
        isolate();
        let folder = tempfile::tempdir().unwrap();
        let git = Git::at(folder.path());
        git.run(&["init", "--quiet"]).unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "one"])
            .unwrap();
        folder
    }

    #[test]
    fn nobody_is_judged_while_git_writes() {
        let folder = folder();
        let git = Git::at(folder.path());
        let place = |name: &str| folder.path().join(".git").join(name);
        let mut quiet = Quiet::around(folder.path(), THEIRS).unwrap();
        assert!(quiet.lasts(&git));
        fs::write(place("index.lock"), "").unwrap();
        fs::write(place("MERGE_HEAD"), HIS).unwrap();
        assert!(quiet.lasts(&git), "half a checkout is worse");
        fs::remove_file(place("index.lock")).unwrap();
        assert!(!quiet.lasts(&git));
    }

    #[test]
    fn our_own_steps_are_no_disturbance_and_those_of_others_are() {
        let folder = folder();
        let git = Git::at(folder.path());
        let merge_head = folder.path().join(".git/MERGE_HEAD");
        let mut quiet = Quiet::around(folder.path(), THEIRS).unwrap();
        fs::write(&merge_head, format!("{THEIRS}\n")).unwrap();
        assert!(quiet.lasts(&git));
        fs::remove_file(&merge_head).unwrap();
        assert!(!quiet.lasts(&git), "somebody took it back");

        let head = git.text(&["rev-parse", "HEAD"]).unwrap();
        let mut quiet = Quiet::around(folder.path(), &head).unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "ours"])
            .unwrap();
        assert!(quiet.lasts(&git), "it has arrived");

        let mut quiet = Quiet::around(folder.path(), THEIRS).unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
            .unwrap();
        assert!(!quiet.lasts(&git));
    }
}
