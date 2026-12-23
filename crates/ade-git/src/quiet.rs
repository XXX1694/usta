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
    act: String,
    stood_at: (Vec<u8>, Option<u64>),
    has_begun: bool,
    is_done: bool,
}

impl Quiet {
    pub(crate) fn around(root: &Path, theirs: &str, named: &str) -> Result<Self, GitError> {
        let folder = repo::git_dir(&repo::open(root)?)?;
        let mut quiet = Self {
            lock: folder.join("index.lock"),
            merge_head: folder.join("MERGE_HEAD"),
            head: folder.join("HEAD"),
            moves: folder.join("logs/HEAD"),
            theirs: theirs.to_owned(),
            act: format!("\tmerge {named}: "),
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
        self.is_done = match fs::read(&self.moves) {
            Ok(moves) => {
                let moves = String::from_utf8_lossy(&moves);
                let last = moves.lines().next_back().unwrap_or_default();
                self.stands_at() != self.stood_at && last.contains(&self.act)
            }
            Err(_) => {
                let ours = ["merge-base", "--is-ancestor", &self.theirs, "HEAD"];
                git.succeeds(&ours).unwrap_or(false)
            }
        };
        self.is_done
    }

    pub(crate) fn lasts(&mut self, git: &Git<'_>) -> bool {
        if self.is_done {
            return true;
        }
        let is_written = self.lock.exists();
        let merging = fs::read_to_string(&self.merge_head).ok();
        let has_moved = self.stands_at() != self.stood_at;
        match merging.as_deref().map(str::trim) {
            Some(merging) if merging == self.theirs => self.has_begun = true,
            Some("") => {}
            Some(_) => return false,
            None if self.has_begun && !has_moved => return self.has_arrived(git),
            None => {}
        }
        !has_moved || is_written || self.has_arrived(git)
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
    fn a_moved_head_waits_until_the_files_are_written() {
        let folder = folder();
        let git = Git::at(folder.path());
        let place = |name: &str| folder.path().join(".git").join(name);
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main").unwrap();
        assert!(quiet.lasts(&git));
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
            .unwrap();
        fs::write(place("index.lock"), "").unwrap();
        assert!(quiet.lasts(&git), "half a checkout is worse");
        fs::remove_file(place("index.lock")).unwrap();
        assert!(!quiet.lasts(&git));
    }

    #[test]
    fn a_merge_of_somebody_else_is_seen_also_while_he_writes() {
        let folder = folder();
        let git = Git::at(folder.path());
        let place = |name: &str| folder.path().join(".git").join(name);
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main").unwrap();
        fs::write(place("index.lock"), "").unwrap();
        fs::write(place("MERGE_HEAD"), HIS).unwrap();
        assert!(!quiet.lasts(&git), "he could not begin while we write");
    }

    #[test]
    fn our_own_steps_are_no_disturbance_and_those_of_others_are() {
        let folder = folder();
        let git = Git::at(folder.path());
        let merge_head = folder.path().join(".git/MERGE_HEAD");
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main").unwrap();
        fs::write(&merge_head, format!("{THEIRS}\n")).unwrap();
        assert!(quiet.lasts(&git));
        fs::remove_file(&merge_head).unwrap();
        assert!(!quiet.lasts(&git), "somebody took it back");

        git.run(&["branch", "side"]).unwrap();
        git.run(&["checkout", "--quiet", "side"]).unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "side"])
            .unwrap();
        git.run(&["checkout", "--quiet", "-"]).unwrap();
        let side = git.text(&["rev-parse", "side"]).unwrap();
        let mut quiet = Quiet::around(folder.path(), &side, "side").unwrap();
        git.run(&["merge", "--quiet", "--no-ff", "--no-edit", "side"])
            .unwrap();
        assert!(quiet.lasts(&git), "it has arrived");

        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main").unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
            .unwrap();
        assert!(!quiet.lasts(&git));
    }
}
