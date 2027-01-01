use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::error::GitError;
#[cfg(target_os = "macos")]
use crate::processes;
use crate::repo;
use crate::run::Git;

pub(crate) const RUNS: &str = "runs";
const TO_SAY_SO: Duration = Duration::from_secs(3);
const RESETS: &str = "\treset: ";

pub(crate) const OWN: &str = "own";

type Place = (Vec<u8>, Option<u64>);
type Print = (u64, SystemTime, u64);

pub(crate) struct Staged {
    pub(crate) tree: Option<String>,
    pub(crate) is_whole: bool,
}

struct Doubt {
    since: Instant,
    gits: Vec<i32>,
}

impl Doubt {
    fn about(leader: Option<u32>) -> Self {
        Self {
            since: Instant::now(),
            gits: gits_led_by(leader),
        }
    }

    fn lasts(&self) -> bool {
        self.since.elapsed() < TO_SAY_SO && one_works(&self.gits)
    }
}

enum Merge {
    Fine,
    Unsure,
    PutBack,
}

pub(crate) struct Quiet {
    lock: PathBuf,
    merge_head: PathBuf,
    head: PathBuf,
    moves: PathBuf,
    theirs: String,
    act: String,
    stood_at: Place,
    began_at: Option<u64>,
    index: PathBuf,
    written: Option<Print>,
    sign: PathBuf,
    came: Option<PathBuf>,
    pub(crate) leader: Option<u32>,
    stash: PathBuf,
    stashed_at: Option<Vec<u8>>,
    foretold: Option<String>,
    was_there: bool,
    has_begun: bool,
    stands: bool,
    merged: Option<String>,
    known: (Option<String>, Option<u64>),
    has_reset: bool,
    gone: Option<Doubt>,
    is_reset_by_another: bool,
    noticed: Option<(Option<Print>, Doubt)>,
    is_hidden: bool,
    is_done: bool,
}

impl Quiet {
    pub(crate) fn around(
        root: &Path,
        theirs: &str,
        named: &str,
        foretold: Option<&str>,
    ) -> Result<Self, GitError> {
        let repo = repo::open(root)?;
        let folder = repo::git_dir(&repo)?;
        let stash = repo::common_dir(&repo)?.join("refs/stash");
        let mut quiet = Self {
            lock: folder.join("index.lock"),
            merge_head: folder.join("MERGE_HEAD"),
            head: folder.join("HEAD"),
            moves: folder.join("logs/HEAD"),
            theirs: theirs.to_owned(),
            act: format!("\tmerge {named}: "),
            stood_at: Default::default(),
            began_at: None,
            index: folder.join("index"),
            written: None,
            sign: folder.join("AUTO_MERGE"),
            came: None,
            leader: None,
            stashed_at: fs::read(&stash).ok(),
            stash,
            foretold: foretold.map(str::to_owned),
            was_there: false,
            has_begun: false,
            stands: true,
            merged: foretold.map(str::to_owned),
            known: (None, None),
            has_reset: false,
            gone: None,
            is_reset_by_another: false,
            noticed: None,
            is_hidden: false,
            is_done: false,
        };
        quiet.stood_at = quiet.stands_at();
        quiet.began_at = quiet.stood_at.1;
        quiet.written = quiet.print_of_the_index();
        if quiet.shows_the_sign() {
            quiet.foretold = None;
        }
        Ok(quiet)
    }

    pub(crate) fn is_told_by(&mut self, came: PathBuf) {
        self.came = Some(came);
    }

    fn beside_the_gate(&self, name: &str) -> Option<PathBuf> {
        self.came.as_ref().map(|came| came.with_file_name(name))
    }

    fn a_check_hides_it(&self) -> bool {
        let runs = self.beside_the_gate(RUNS).is_some_and(|runs| runs.exists());
        runs && self.leaves_a_stash()
    }

    pub(crate) fn leaves_a_stash(&self) -> bool {
        let stashed = fs::read(&self.stash).ok();
        stashed.is_some() && stashed != self.stashed_at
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
            self.is_reset_by_another |= line.contains(RESETS);
            if line.contains(&self.act) {
                self.has_reset = true;
                self.written = None;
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

    fn print_of_the_index(&self) -> Option<Print> {
        let found = fs::metadata(&self.index).ok()?;
        Some((found.ino(), found.modified().ok()?, found.len()))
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

    fn is_touched_by_another(&mut self, staged: impl Fn() -> Result<Staged, GitError>) -> bool {
        let written = self.print_of_the_index();
        if written == self.written {
            return false;
        }
        let Ok(Staged { tree, is_whole }) = staged() else {
            return false;
        };
        match self.how_the_merge_is(is_whole) {
            Merge::Fine => {}
            Merge::Unsure => return false,
            Merge::PutBack => return true,
        }
        let may_still_say_so = self.may_still_say_so(written);
        let by_the_check = self.last_written_by_the_check();
        let is_by_the_check = by_the_check.is_some() && by_the_check == written.map(|(at, ..)| at);
        if !is_by_the_check && may_still_say_so {
            return false;
        }
        if written.is_none() || self.print_of_the_index() != written {
            return false;
        }
        let is_as_the_check_left_it = (&tree, by_the_check) == (&self.known.0, self.known.1);
        let is_known = tree.is_some() && (is_as_the_check_left_it || tree == self.merged);
        if !is_by_the_check && !is_known {
            return true;
        }
        (self.written, self.known) = (written, (tree, by_the_check));
        false
    }

    fn how_the_merge_is(&mut self, is_whole: bool) -> Merge {
        if is_whole {
            self.has_reset = false;
            self.gone = None;
            return Merge::Fine;
        }
        let leader = self.leader;
        let doubt = self.gone.get_or_insert_with(|| Doubt::about(leader));
        let may_still_say_so = doubt.lasts();
        if self.has_moved() {
            return Merge::Unsure;
        }
        if self.is_reset_by_another {
            return Merge::PutBack;
        }
        if self.has_reset {
            self.gone = None;
            return Merge::Fine;
        }
        match may_still_say_so {
            true => Merge::Unsure,
            false => Merge::PutBack,
        }
    }

    fn may_still_say_so(&mut self, written: Option<Print>) -> bool {
        if self.noticed.as_ref().map(|(noticed, _)| *noticed) != Some(written) {
            self.noticed = Some((written, Doubt::about(self.leader)));
        }
        self.noticed
            .as_ref()
            .is_some_and(|(_, doubt)| doubt.lasts())
    }

    fn last_written_by_the_check(&self) -> Option<u64> {
        let told = fs::read_to_string(self.beside_the_gate(OWN)?).ok()?;
        told.split_whitespace().next()?.parse().ok()
    }

    pub(crate) fn was_reset_by_another(&mut self) -> bool {
        let _ = self.has_moved();
        self.is_reset_by_another
    }

    pub(crate) fn began_at(&self) -> Option<u64> {
        self.began_at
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
        staged: impl Fn() -> Result<Staged, GitError>,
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
        if self.is_reset_by_another && !has_moved {
            return false;
        }
        let hides_it = self.a_check_hides_it();
        if is_written && !hides_it {
            return true;
        }
        if has_come && !self.was_there {
            self.was_there = true;
            self.written = None;
        }
        if has_moved {
            return self.goes_on(git);
        }
        if hides_it {
            self.is_hidden = true;
            return !self.is_touched_by_another(staged);
        }
        if std::mem::take(&mut self.is_hidden) {
            self.written = None;
        }
        !self.is_gone(is_there)
    }
}

#[cfg(target_os = "macos")]
fn gits_led_by(leader: Option<u32>) -> Vec<i32> {
    let mut group = leader.map(processes::of_group).unwrap_or_default();
    group.retain(|process| processes::is_git(*process));
    group
}

#[cfg(not(target_os = "macos"))]
fn gits_led_by(_: Option<u32>) -> Vec<i32> {
    Vec::new()
}

#[cfg(target_os = "macos")]
fn one_works(gits: &[i32]) -> bool {
    gits.iter().any(|git| processes::is_git(*git))
}

#[cfg(not(target_os = "macos"))]
fn one_works(_: &[i32]) -> bool {
    false
}

fn leads_elsewhere(line: &str) -> bool {
    let mut commits = line.split(' ');
    commits.next() != commits.next()
}

#[cfg(test)]
mod tests;
