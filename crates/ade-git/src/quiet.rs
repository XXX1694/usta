use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

pub(crate) const RUNS: &str = "runs";
const UNTIL_ITS_WORD: Duration = Duration::from_secs(5);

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
    stands: bool,
    gone_since: Option<Instant>,
    is_reset_by_the_check: bool,
    is_reset_by_another: bool,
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
            stands: true,
            gone_since: None,
            is_reset_by_the_check: false,
            is_reset_by_another: false,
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

    fn a_check_may_hide_it(&self) -> bool {
        let runs = self.came.as_ref().map(|came| came.with_file_name(RUNS));
        runs.is_some_and(|runs| runs.exists())
    }

    fn a_check_has_begun(&self) -> bool {
        self.came.as_ref().is_some_and(|came| came.exists())
    }

    fn stands_at(&self) -> Place {
        let log = fs::metadata(&self.moves).ok().map(|found| found.len());
        (fs::read(&self.head).unwrap_or_default(), log)
    }

    fn told_since(&self) -> Option<Vec<String>> {
        let log = fs::read(&self.moves).ok()?;
        let since = usize::try_from(self.stood_at.1.unwrap_or_default()).unwrap_or(usize::MAX);
        let since = String::from_utf8_lossy(log.get(since..).unwrap_or_default());
        Some(since.lines().map(str::to_owned).collect())
    }

    fn has_moved(&mut self) -> bool {
        let stands_at = self.stands_at();
        if stands_at == self.stood_at {
            return false;
        }
        let told = self.told_since();
        let leads_nowhere = |told: &Vec<String>| !told.iter().any(|line| leads_elsewhere(line));
        if stands_at.0 != self.stood_at.0 || !told.as_ref().is_some_and(leads_nowhere) {
            return true;
        }
        for line in told.iter().flatten() {
            match line.contains(&self.act) {
                true => self.is_reset_by_the_check = true,
                false => self.is_reset_by_another = true,
            }
        }
        self.stood_at = stands_at;
        false
    }

    fn has_arrived(&self, git: &Git<'_>) -> Result<bool, GitError> {
        let holds_theirs =
            |commit: &str| git.succeeds(&["merge-base", "--is-ancestor", &self.theirs, commit]);
        let Some(told) = self.told_since() else {
            return holds_theirs("HEAD");
        };
        let ours = told.iter().filter(|line| line.contains(&self.act));
        for commit in ours.filter_map(|line| line.split(' ').nth(1)) {
            if holds_theirs(commit)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn goes_on(&mut self, git: &Git<'_>) -> bool {
        match self.has_arrived(git) {
            Ok(is_done) => {
                self.is_done = is_done;
                is_done
            }
            Err(_) => true,
        }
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

    fn is_gone(&mut self, is_there: impl Fn() -> Result<bool, GitError>) -> bool {
        let written = self.print_of_the_index();
        if written != self.written
            && let Ok(stands) = is_there()
        {
            self.written = written;
            self.stands = stands;
            self.was_there |= stands;
        }
        (self.was_there || self.has_begun) && !self.stands
    }

    fn is_hidden_by_the_check(&mut self) -> bool {
        if !self.a_check_may_hide_it() || self.is_reset_by_another {
            return false;
        }
        let since = self.gone_since.get_or_insert_with(Instant::now);
        self.is_reset_by_the_check || since.elapsed() < UNTIL_ITS_WORD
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

    pub(crate) fn lasts(
        &mut self,
        git: &Git<'_>,
        is_there: impl Fn() -> Result<bool, GitError>,
    ) -> bool {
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
            None if self.has_begun && !has_moved => return self.goes_on(git),
            None => {}
        }
        if is_written {
            return true;
        }
        if has_come && !self.was_there {
            self.was_there = true;
            self.written = None;
        }
        if has_moved {
            return self.goes_on(git);
        }
        if self.is_gone(is_there) {
            return self.is_hidden_by_the_check();
        }
        self.gone_since = None;
        true
    }
}

fn leads_elsewhere(line: &str) -> bool {
    let mut commits = line.split(' ');
    commits.next() != commits.next()
}

#[cfg(test)]
mod tests;
