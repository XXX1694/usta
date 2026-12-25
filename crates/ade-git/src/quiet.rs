use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

type Place = (Vec<u8>, Option<u64>);

pub(crate) struct Quiet {
    lock: PathBuf,
    merge_head: PathBuf,
    head: PathBuf,
    moves: PathBuf,
    theirs: String,
    act: String,
    stood_at: Place,
    index: PathBuf,
    written: Option<(SystemTime, u64)>,
    sign: PathBuf,
    came: Option<PathBuf>,
    foretold: Option<String>,
    was_there: bool,
    has_begun: bool,
    is_done: bool,
}

impl Quiet {
    pub(crate) fn around(
        root: &Path,
        theirs: &str,
        named: &str,
        foretold: Option<&str>,
    ) -> Result<Self, GitError> {
        let folder = repo::git_dir(&repo::open(root)?)?;
        let mut quiet = Self {
            lock: folder.join("index.lock"),
            merge_head: folder.join("MERGE_HEAD"),
            head: folder.join("HEAD"),
            moves: folder.join("logs/HEAD"),
            theirs: theirs.to_owned(),
            act: format!("\tmerge {named}: "),
            stood_at: Default::default(),
            index: folder.join("index"),
            written: None,
            sign: folder.join("AUTO_MERGE"),
            came: None,
            foretold: foretold.map(str::to_owned),
            was_there: false,
            has_begun: false,
            is_done: false,
        };
        quiet.stood_at = quiet.stands_at();
        quiet.written = quiet.print_of_the_index();
        if quiet.shows_the_sign() {
            quiet.foretold = None;
        }
        Ok(quiet)
    }

    pub(crate) fn is_told_by(&mut self, came: PathBuf) {
        self.came = Some(came);
    }

    fn a_check_has_begun(&self) -> bool {
        self.came.as_ref().is_some_and(|came| came.exists())
    }

    fn stands_at(&self) -> Place {
        let log = fs::metadata(&self.moves).ok().map(|found| found.len());
        (fs::read(&self.head).unwrap_or_default(), log)
    }

    fn moves_since(&self) -> Option<Vec<String>> {
        let log = fs::read(&self.moves).ok()?;
        let since = usize::try_from(self.stood_at.1.unwrap_or_default()).unwrap_or(usize::MAX);
        let since = String::from_utf8_lossy(log.get(since..).unwrap_or_default());
        let moves = since.lines().filter(|line| leads_elsewhere(line));
        Some(moves.map(str::to_owned).collect())
    }

    fn has_moved(&mut self) -> bool {
        let stands_at = self.stands_at();
        if stands_at == self.stood_at {
            return false;
        }
        let is_on_the_same_branch = stands_at.0 == self.stood_at.0;
        if is_on_the_same_branch && self.moves_since().is_some_and(|moves| moves.is_empty()) {
            self.stood_at = stands_at;
            return false;
        }
        true
    }

    fn has_arrived(&mut self, git: &Git<'_>) -> bool {
        let holds_theirs = |commit: &str| {
            let ours = ["merge-base", "--is-ancestor", &self.theirs, commit];
            git.succeeds(&ours).unwrap_or(false)
        };
        self.is_done = match self.moves_since() {
            Some(moves) => moves
                .iter()
                .filter(|line| line.contains(&self.act))
                .filter_map(|line| line.split(' ').nth(1))
                .any(holds_theirs),
            None => holds_theirs("HEAD"),
        };
        self.is_done
    }

    fn shows_the_sign(&self) -> bool {
        self.foretold.as_deref().is_some_and(|foretold| {
            fs::read_to_string(&self.sign).is_ok_and(|tree| tree.trim() == foretold)
        })
    }

    fn print_of_the_index(&self) -> Option<(SystemTime, u64)> {
        let found = fs::metadata(&self.index).ok()?;
        Some((found.modified().ok()?, found.len()))
    }

    fn was_taken_back(&mut self, is_there: impl Fn() -> bool) -> bool {
        let written = self.print_of_the_index();
        if written == self.written {
            return false;
        }
        self.written = written;
        let stands = is_there();
        let is_gone = (self.was_there || self.has_begun) && !stands;
        self.was_there |= stands;
        is_gone
    }

    pub(crate) fn writes(&self) -> bool {
        self.lock.exists() && !self.a_check_has_begun() && !self.another_merge_stands()
    }

    fn another_merge_stands(&self) -> bool {
        fs::read_to_string(&self.merge_head).is_ok_and(|merging| {
            let merging = merging.trim();
            !merging.is_empty() && merging != self.theirs
        })
    }

    pub(crate) fn lasts(&mut self, git: &Git<'_>, is_there: impl Fn() -> bool) -> bool {
        if self.is_done {
            return true;
        }
        let has_come = self.shows_the_sign() || self.a_check_has_begun();
        let is_written = self.lock.exists();
        let merging = fs::read_to_string(&self.merge_head).ok();
        let has_moved = self.has_moved();
        match merging.as_deref().map(str::trim) {
            Some(merging) if merging == self.theirs => self.has_begun = true,
            Some("") => {}
            Some(_) => return false,
            None if self.has_begun && !has_moved => return self.has_arrived(git),
            None => {}
        }
        if is_written {
            return true;
        }
        if has_come && !self.was_there {
            self.was_there = true;
            self.written = None;
        }
        match has_moved {
            true => self.has_arrived(git),
            false => !self.was_taken_back(is_there),
        }
    }
}

fn leads_elsewhere(line: &str) -> bool {
    let mut commits = line.split(' ');
    commits.next() != commits.next()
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
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
        assert!(quiet.lasts(&git, || true));
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
            .unwrap();
        fs::write(place("index.lock"), "").unwrap();
        assert!(quiet.lasts(&git, || true), "half a checkout is worse");
        fs::remove_file(place("index.lock")).unwrap();
        assert!(!quiet.lasts(&git, || true));
    }

    #[test]
    fn a_merge_of_somebody_else_is_seen_also_while_he_writes() {
        let folder = folder();
        let git = Git::at(folder.path());
        let place = |name: &str| folder.path().join(".git").join(name);
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
        fs::write(place("index.lock"), "").unwrap();
        fs::write(place("MERGE_HEAD"), HIS).unwrap();
        assert!(
            !quiet.lasts(&git, || true),
            "he could not begin while we write"
        );
        assert!(!quiet.writes(), "the lock is his");
        fs::remove_file(place("MERGE_HEAD")).unwrap();
        assert!(quiet.writes());
    }

    #[test]
    fn our_own_steps_are_no_disturbance_and_those_of_others_are() {
        let folder = folder();
        let git = Git::at(folder.path());
        let merge_head = folder.path().join(".git/MERGE_HEAD");
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
        fs::write(&merge_head, format!("{THEIRS}\n")).unwrap();
        assert!(quiet.lasts(&git, || true));
        fs::remove_file(&merge_head).unwrap();
        assert!(!quiet.lasts(&git, || true), "somebody took it back");

        git.run(&["branch", "side"]).unwrap();
        git.run(&["checkout", "--quiet", "side"]).unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "side"])
            .unwrap();
        git.run(&["checkout", "--quiet", "-"]).unwrap();
        let side = git.text(&["rev-parse", "side"]).unwrap();
        let mut quiet = Quiet::around(folder.path(), &side, "side", None).unwrap();
        git.run(&["merge", "--quiet", "--no-ff", "--no-edit", "side"])
            .unwrap();
        assert!(quiet.lasts(&git, || true), "it has arrived");

        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
        git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
            .unwrap();
        assert!(!quiet.lasts(&git, || true));
    }

    #[test]
    fn a_merge_that_left_the_index_again_was_taken_back() {
        let folder = folder();
        let git = Git::at(folder.path());
        let index = folder.path().join(".git/index");
        let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
        assert!(quiet.lasts(&git, || false), "it has not come yet");
        fs::write(&index, "merged").unwrap();
        assert!(quiet.lasts(&git, || true));
        fs::write(&index, "merged, and a check staged a file").unwrap();
        assert!(quiet.lasts(&git, || true));
        fs::write(&index, "as before").unwrap();
        assert!(!quiet.lasts(&git, || false));
    }

    #[test]
    fn a_merge_taken_back_before_anybody_looked_is_seen_by_its_own_sign() {
        let folder = folder();
        let git = Git::at(folder.path());
        let place = |name: &str| folder.path().join(".git").join(name);
        let around = || Quiet::around(folder.path(), THEIRS, "origin/main", Some(HIS)).unwrap();
        let mut quiet = around();
        fs::write(place("index"), "merged").unwrap();
        fs::write(place("AUTO_MERGE"), format!("{HIS}\n")).unwrap();
        assert!(
            !quiet.lasts(&git, || false),
            "it came and went between two looks"
        );
        fs::remove_file(place("AUTO_MERGE")).unwrap();

        let mut quiet = around();
        fs::write(place("index"), "merged, and taken back").unwrap();
        assert!(quiet.lasts(&git, || false));
        fs::write(place("AUTO_MERGE"), format!("{HIS}\n")).unwrap();
        assert!(!quiet.lasts(&git, || false), "the sign came after the look");

        let mut quiet = around();
        fs::write(place("index"), "refreshed").unwrap();
        assert!(
            quiet.lasts(&git, || false),
            "the sign is from an older merge"
        );
    }

    #[test]
    fn a_line_in_the_log_that_leads_nowhere_is_no_arrival() {
        let folder = folder();
        let git = Git::at(folder.path());
        let log = folder.path().join(".git/logs/HEAD");
        let head = git.text(&["rev-parse", "HEAD"]).unwrap();
        let mut quiet = Quiet::around(folder.path(), &head, "origin/main", None).unwrap();
        let says = |from: &str, to: &str| {
            let mut told = fs::read_to_string(&log).unwrap();
            told.push_str(&format!(
                "{from} {to} U <u@example.invalid> 0 +0000\tmerge origin/main: updating HEAD\n"
            ));
            fs::write(&log, told).unwrap();
        };
        says(&head, &head);
        assert!(quiet.lasts(&git, || true));
        assert!(!quiet.is_done, "a reset of the check itself");
        says(HIS, &head);
        assert!(quiet.lasts(&git, || true));
        assert!(quiet.is_done, "told before the branch itself has moved");
    }
}
