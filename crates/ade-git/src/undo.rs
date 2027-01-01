use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime};
use std::{process, thread};

use crate::error::GitError;
use crate::foresight::{as_lines, changed, names_in};
use crate::halfway::{Halfway, halfway};
use crate::join::Joined;
use crate::join::back::takes_back;
use crate::leftover;
use crate::quiet::Staged;
use crate::repo;
use crate::run::Git;

const MERGE_HEAD: &str = "MERGE_HEAD";
const MERGE_MODE: &str = "MERGE_MODE";
const MERGE_MSG: &str = "MERGE_MSG";
const INDEX: &str = "index";
const OWN: &str = "usta";
const EMPTY_MARK: &str = "MERGE_HEAD.usta";
const BUSY: Duration = Duration::from_secs(5);
const LOOKS_AGAIN: Duration = Duration::from_millis(20);
const NEVER_FORWARDS: &str = "no-ff";

static LOOKS: AtomicU32 = AtomicU32::new(0);

pub(crate) struct Meanwhile {
    pub(crate) was_reset_by_another: bool,
    pub(crate) log_began_at: Option<u64>,
}

pub(crate) struct Before {
    branch: Option<String>,
    head: String,
    theirs: String,
    named: String,
    staged: Option<String>,
    merged: Option<String>,
    brought: HashSet<String>,
}

impl Before {
    pub(crate) fn seen(
        git: &Git<'_>,
        theirs: &str,
        merged: Option<String>,
    ) -> Result<Self, GitError> {
        let head = commit(git, "HEAD")?;
        let brought = match merged.as_deref() {
            Some(merged) => changed(git, "ACDMT", &head, merged)?,
            None => Vec::new(),
        };
        Ok(Self {
            branch: branch(git)?,
            head,
            theirs: commit(git, theirs)?,
            named: theirs.to_owned(),
            staged: staged(git)?,
            merged,
            brought: brought.into_iter().collect(),
        })
    }

    pub(crate) fn head(&self) -> &str {
        &self.head
    }

    pub(crate) fn brought(&self) -> impl Iterator<Item = String> {
        self.brought.iter().cloned()
    }

    pub(crate) fn theirs(&self) -> &str {
        &self.theirs
    }

    pub(crate) fn foretold(&self) -> Option<&str> {
        self.merged.as_deref()
    }

    pub(crate) fn holds_theirs(&self, git: &Git<'_>) -> Result<bool, GitError> {
        Ok(self.brought.is_empty() || !self.is_not_there(git)?)
    }

    pub(crate) fn stands_now(&self, git: &Git<'_>) -> Result<Staged, GitError> {
        let tree = staged(git)?;
        let differs = match tree.as_deref() {
            Some(tree) => changed(git, "ACDMT", &self.head, tree)?
                .into_iter()
                .collect(),
            None => differs_from(git, &self.head)?,
        };
        let is_whole = self.brought.is_subset(&differs);
        Ok(Staged { tree, is_whole })
    }

    pub(crate) fn arrives(&self, git: &Git<'_>) -> Result<Joined, GitError> {
        if branch(git)? == self.branch && self.is_kept_whole(git)? {
            Ok(Joined::Whole)
        } else {
            Err(GitError::WentOn)
        }
    }

    fn has_arrived(&self, git: &Git<'_>) -> Result<bool, GitError> {
        let place = self.branch.as_deref().unwrap_or("HEAD");
        git.succeeds(&["merge-base", "--is-ancestor", &self.theirs, place])
    }

    fn clears_what_is_left(&self, git: &Git<'_>) -> Result<(), GitError> {
        let holds_it = ["merge-base", "--is-ancestor", &self.theirs, "HEAD"];
        let is_left = merging(git)?.as_deref() == Some(self.theirs.as_str());
        if is_left && git.succeeds(&holds_it)? {
            git.run(&["merge", "--quit"])?;
        }
        Ok(())
    }

    fn is_kept_whole(&self, git: &Git<'_>) -> Result<bool, GitError> {
        let differs = differs_from(git, &self.head)?;
        Ok(self.brought.iter().all(|path| differs.contains(path)))
    }

    pub(crate) fn clears_locks(&self, root: &Path, since: SystemTime) -> Result<(), GitError> {
        leftover::clears_locks(root, self.branch.as_deref(), since)
    }

    pub(crate) fn restore(
        self,
        root: &Path,
        stopped: GitError,
        meanwhile: &Meanwhile,
    ) -> Result<Joined, GitError> {
        let git = Git::at(root);
        clears_an_empty_mark(root)?;
        if self.has_arrived(&git)? {
            self.clears_what_is_left(&git)?;
            return self.arrives(&git);
        }
        let merging = merging(&git)?;
        let is_here = branch(&git)? == self.branch;
        let is_begun_here = is_here && merging.as_deref() == Some(self.theirs.as_str());
        let is_ours = is_begun_here && !meanwhile.was_reset_by_another;
        match halfway(&repo::open(root)?) {
            Some(Halfway::Merge) if is_ours => {}
            Some(begun) => return Err(GitError::Unfinished(begun)),
            None => {}
        }
        let has_moved = !is_here || commit(&git, "HEAD")? != self.head;
        let staged = staged(&git)?;
        if merging.is_none() && (has_moved || staged == self.staged) {
            return Err(stopped);
        }
        let is_exact = !has_moved && staged.is_some() && staged == self.merged;
        if is_exact && self.takes_back(&git, root, is_ours, meanwhile.log_began_at)? {
            return Err(stopped);
        }
        if self.merged.is_none() && is_ours && !has_moved {
            let conflicts = conflicts_of(&git)?;
            if !conflicts.is_empty() {
                git.run(&["merge", "--abort"])?;
                return Ok(Joined::Conflicts(conflicts));
            }
        }
        if self.is_not_there(&git)? {
            if is_ours {
                git.run(&["merge", "--quit"])?;
            }
            return Err(stopped);
        }
        if merging.is_none() {
            if !self.is_all_there(&git)? {
                return Err(GitError::PartlyThere(Box::new(stopped)));
            }
            self.mark(root)?;
        }
        Err(GitError::LeftStanding(Box::new(stopped)))
    }

    fn takes_back(
        &self,
        git: &Git<'_>,
        root: &Path,
        is_ours: bool,
        log_began_at: Option<u64>,
    ) -> Result<bool, GitError> {
        let Some(merged) = self.merged.as_deref() else {
            return Ok(false);
        };
        if self.has_a_file_again(git, root, merged)? {
            return Ok(false);
        }
        takes_back(
            git,
            (merged, &self.head),
            is_ours.then_some(self.theirs.as_str()),
            &as_lines(self.brought()),
            log_began_at,
        )
    }

    fn has_a_file_again(&self, git: &Git<'_>, root: &Path, merged: &str) -> Result<bool, GitError> {
        let came: HashSet<String> = changed(git, "A", &self.head, merged)?
            .iter()
            .map(|path| path.to_lowercase())
            .collect();
        let went = changed(git, "D", &self.head, merged)?;
        Ok(went
            .iter()
            .filter(|path| !came.contains(&path.to_lowercase()))
            .any(|path| fs::symlink_metadata(root.join(path)).is_ok()))
    }

    fn is_all_there(&self, git: &Git<'_>) -> Result<bool, GitError> {
        match self.merged.as_deref() {
            Some(merged) => self.stands_as_in(git, merged),
            None => Ok(false),
        }
    }

    fn is_not_there(&self, git: &Git<'_>) -> Result<bool, GitError> {
        match self.merged {
            Some(_) => self.stands_as_in(git, &self.head),
            None => Ok(false),
        }
    }

    fn stands_as_in(&self, git: &Git<'_>, tree: &str) -> Result<bool, GitError> {
        Ok(self.brought.is_disjoint(&differs_from(git, tree)?))
    }

    fn mark(&self, root: &Path) -> Result<(), GitError> {
        let folder = repo::git_dir(&repo::open(root)?)?;
        let named = self.named.trim_start_matches("refs/remotes/");
        for (file, text) in [
            (MERGE_MSG, format!("Merge {named}\n")),
            (MERGE_MODE, NEVER_FORWARDS.to_owned()),
            (MERGE_HEAD, format!("{}\n", self.theirs)),
        ] {
            let made = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(folder.join(file));
            match made {
                Ok(mut made) => made.write_all(text.as_bytes())?,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }
}

pub(crate) fn gives_back_a_mark(repo: &gix::Repository) -> Result<(), GitError> {
    let folder = repo::git_dir(repo)?;
    let aside = folder.join(EMPTY_MARK);
    if fs::metadata(&aside).is_ok_and(|found| found.len() > 0) {
        let _ = fs::hard_link(&aside, folder.join(MERGE_HEAD));
        fs::remove_file(&aside)?;
    }
    Ok(())
}

fn clears_an_empty_mark(root: &Path) -> Result<(), GitError> {
    let folder = repo::git_dir(&repo::open(root)?)?;
    let (mark, aside) = (folder.join(MERGE_HEAD), folder.join(EMPTY_MARK));
    let is_empty = |place: &Path| fs::metadata(place).is_ok_and(|found| found.len() == 0);
    if !is_empty(&mark) {
        return Ok(());
    }
    fs::rename(&mark, &aside)?;
    let begun = Instant::now();
    while is_empty(&aside) && begun.elapsed() < BUSY {
        thread::sleep(LOOKS_AGAIN);
    }
    if !is_empty(&aside) {
        let _ = fs::hard_link(&aside, &mark);
    }
    Ok(fs::remove_file(&aside)?)
}

fn differs_from(git: &Git<'_>, tree: &str) -> Result<HashSet<String>, GitError> {
    let list = ["diff-index", "--cached", "--name-only", "-z", tree];
    Ok(names_in(&git.run(&list)?).into_iter().collect())
}

fn commit(git: &Git<'_>, name: &str) -> Result<String, GitError> {
    git.text(&["rev-parse", "--verify", &format!("{name}^{{commit}}")])
}

fn branch(git: &Git<'_>) -> Result<Option<String>, GitError> {
    let output = git.output(&["symbolic-ref", "--quiet", "HEAD"])?;
    let named = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    Ok(output.status.success().then_some(named))
}

fn merging(git: &Git<'_>) -> Result<Option<String>, GitError> {
    let output = git.output(&["rev-parse", "--quiet", "--verify", MERGE_HEAD])?;
    let found = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    Ok(Some(found).filter(|found| output.status.success() && !found.is_empty()))
}

fn staged(git: &Git<'_>) -> Result<Option<String>, GitError> {
    let folder = repo::git_dir(&repo::open(git.dir())?)?;
    let own = folder.join(OWN);
    fs::create_dir_all(&own)?;
    let look = LOOKS.fetch_add(1, Ordering::Relaxed);
    let copy = own.join(format!("looked-{}-{look}.index", process::id()));
    if let Err(error) = fs::copy(folder.join(INDEX), &copy)
        && error.kind() != ErrorKind::NotFound
    {
        return Err(error.into());
    }
    let output = Git::at(git.dir())
        .with("GIT_INDEX_FILE", repo::utf8(&copy)?)
        .output(&["write-tree"]);
    let _ = fs::remove_file(&copy);
    let output = output?;
    let tree = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    Ok(output.status.success().then_some(tree))
}

fn conflicts_of(git: &Git<'_>) -> Result<Vec<String>, GitError> {
    let listing = git.run(&["diff", "--name-only", "--diff-filter=U", "-z"])?;
    Ok(names_in(&listing))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use super::*;
    use crate::run::isolate;

    #[test]
    fn a_look_at_the_index_asks_nobody_for_its_lock() {
        isolate();
        let folder = tempfile::tempdir().unwrap();
        let git = Git::at(folder.path());
        git.run(&["init", "--quiet"]).unwrap();
        fs::write(folder.path().join("a.txt"), "one\n").unwrap();
        git.run(&["add", "a.txt"]).unwrap();
        let tree = git.text(&["write-tree"]).unwrap();
        let lock = folder.path().join(".git/index.lock");
        fs::write(&lock, "").unwrap();
        let begun = Instant::now();
        assert_eq!(staged(&git).unwrap(), Some(tree));
        assert!(begun.elapsed() < BUSY, "{:?}", begun.elapsed());
        assert!(lock.exists(), "it is somebody else's");
        let own = fs::read_dir(folder.path().join(".git/usta")).unwrap();
        assert_eq!(own.count(), 0, "the copy is gone");
    }

    #[test]
    fn a_person_can_stage_while_usta_looks() {
        isolate();
        let folder = tempfile::tempdir().unwrap();
        let git = Git::at(folder.path());
        git.run(&["init", "--quiet"]).unwrap();
        for number in 0..400 {
            fs::write(folder.path().join(format!("{number}.txt")), "one\n").unwrap();
        }
        git.run(&["add", "-A"]).unwrap();
        let is_over = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                while !is_over.load(Ordering::Relaxed) {
                    staged(&Git::at(folder.path())).unwrap();
                }
            });
            let refused = (0..60).find_map(|number| {
                fs::write(folder.path().join("work.txt"), number.to_string()).unwrap();
                git.run(&["add", "-A"]).err()
            });
            is_over.store(true, Ordering::Relaxed);
            assert!(refused.is_none(), "{refused:?}");
        });
    }
}
