use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::actions::{COMMIT_LIMIT, short_head};
use crate::error::GitError;
use crate::foresight::names_in;
use crate::halfway::{Halfway, halfway};
use crate::join::LIMIT;
use crate::join::reserve::Reserved;
use crate::limit::Limit;
use crate::run::{Git, failure};
use crate::snapshot::FileStatus;
use crate::undo::gives_back_a_mark;
use crate::{hidden, repo, snapshot};

const MARKS: [&str; 2] = ["<<<<<<< ", ">>>>>>> "];
const INDEX_LOCK: &str = "index.lock";
const LOOKS_EVERY: Duration = Duration::from_millis(20);
const WAITS_FOR_GIT: Duration = Duration::from_secs(2);
const MERGE_HEAD: &str = "MERGE_HEAD";
const MERGE_WORDS: &str = "MERGE_MSG";
const WITH_THE_BASE: (&str, &str) = ("merge.conflictStyle", "diff3");
const BEGIN: [&str; 7] = [
    "merge",
    "--no-ff",
    "--no-commit",
    "--no-squash",
    "--no-autostash",
    "--no-edit",
    "--quiet",
];
const FINISH: [&str; 4] = ["commit", "--quiet", "--no-edit", "--cleanup=strip"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Begun {
    Nothing,
    Whole(String),
    Parted(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    Told,
    HasMarks,
    NotAsked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Ours,
    Theirs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sides {
    Both,
    OnlyOurs,
    OnlyTheirs,
    Nobody,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parted {
    pub path: String,
    pub sides: Sides,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merging {
    pub other: String,
    pub left: Vec<Parted>,
    pub settled: Vec<String>,
}

impl Merging {
    pub fn is_whole(&self) -> bool {
        self.left.is_empty()
    }

    pub fn files(&self) -> usize {
        self.left.len() + self.settled.len()
    }

    pub fn left_at(&self, path: &str) -> Option<&Parted> {
        self.left.iter().find(|parted| parted.path == path)
    }

    pub fn is_about(&self, path: &str) -> bool {
        self.left_at(path).is_some() || self.settled.iter().any(|settled| settled == path)
    }
}

impl Sides {
    fn of(stages: &BTreeSet<u8>) -> Self {
        match (stages.contains(&2), stages.contains(&3)) {
            (true, true) => Sides::Both,
            (true, false) => Sides::OnlyOurs,
            (false, true) => Sides::OnlyTheirs,
            (false, false) => Sides::Nobody,
        }
    }

    fn has(self, side: Side) -> bool {
        match side {
            Side::Ours => matches!(self, Sides::Both | Sides::OnlyOurs),
            Side::Theirs => matches!(self, Sides::Both | Sides::OnlyTheirs),
        }
    }
}

fn staged(listing: &[u8]) -> Vec<Parted> {
    let mut found: BTreeMap<String, BTreeSet<u8>> = BTreeMap::new();
    for line in names_in(listing) {
        let Some((head, path)) = line.split_once('\t') else {
            continue;
        };
        let stage = head.rsplit(' ').next().and_then(|stage| stage.parse().ok());
        if let Some(stage) = stage {
            found.entry(path.to_owned()).or_default().insert(stage);
        }
    }
    let parted = found.into_iter().map(|(path, stages)| Parted {
        path,
        sides: Sides::of(&stages),
    });
    parted.collect()
}

fn left_in(git: &Git<'_>) -> Result<Vec<Parted>, GitError> {
    Ok(staged(&git.run(&["ls-files", "--unmerged", "-z"])?))
}

fn named(words: &str) -> Option<&str> {
    let (_, after) = words.lines().next()?.split_once('\'')?;
    after.split_once('\'').map(|(name, _)| name)
}

pub fn merge_here(root: &Path, other: &str) -> Result<Begun, GitError> {
    let repo = repo::open(root)?;
    gives_back_a_mark(&repo)?;
    if let Some(begun) = halfway(&repo) {
        return Err(GitError::Unfinished(begun));
    }
    repo::branch(&repo)?.ok_or(GitError::Detached)?;
    let other = repo::revision(other)?;
    let edited = snapshot::statuses(&repo)?.into_iter();
    let edited = edited.filter(|file| !file.is_untracked());
    let edited: Vec<String> = edited.map(|file| file.path).collect();
    if !edited.is_empty() {
        return Err(GitError::EditsInTheWay(edited));
    }
    let root = repo::root(&repo)?;
    let git = Git::at(&root);
    if git.succeeds(&["merge-base", "--is-ancestor", other, "HEAD"])? {
        return Ok(Begun::Nothing);
    }
    let reserved = Reserved::for_what_comes(&root, other)?;
    hidden::refuse_early(&root, other, false)?;
    let (setting, style) = WITH_THE_BASE;
    let merge = [&BEGIN[..], &[other]].concat();
    let begins = Git::at(&root).set(setting, style);
    let output = begins.output_within(&merge, &Limit::of(LIMIT));
    drop(reserved);
    let is_begun = under_way(&root)?;
    match output {
        Ok(output) if output.status.success() && is_begun => {
            finish_merging(&root).map(Begun::Whole)
        }
        Ok(output) if output.status.success() => Ok(Begun::Nothing),
        Ok(output) => {
            let left = left_in(&git)?;
            if is_begun && !left.is_empty() {
                let left = left.into_iter().map(|parted| parted.path);
                return Ok(Begun::Parted(left.collect()));
            }
            Err(steps_back(&git, is_begun, failure(&merge, &output)))
        }
        Err(error) => Err(steps_back(&git, is_begun, error)),
    }
}

fn steps_back(git: &Git<'_>, is_begun: bool, stopped: GitError) -> GitError {
    match is_begun && git.run(&["merge", "--abort"]).is_err() {
        true => GitError::PartlyThere(Box::new(stopped)),
        false => stopped,
    }
}

fn under_way(root: &Path) -> Result<bool, GitError> {
    Ok(halfway(&repo::open(root)?) == Some(Halfway::Merge))
}

pub fn merging(root: &Path) -> Result<Option<Merging>, GitError> {
    let repo = repo::open(root)?;
    if halfway(&repo) != Some(Halfway::Merge) {
        return Ok(None);
    }
    let (root, folder) = (repo::root(&repo)?, repo::git_dir(&repo)?);
    let git = Git::at(&root);
    let left = left_in(&git)?;
    let settled = staged(&git.run(&["ls-files", "--resolve-undo", "-z"])?).into_iter();
    let settled = settled.map(|settled| settled.path);
    let settled = settled.filter(|path| left.iter().all(|parted| parted.path != *path));
    let words = fs::read_to_string(folder.join(MERGE_WORDS)).unwrap_or_default();
    let other = match named(&words) {
        Some(name) => name.to_owned(),
        None => git.text(&["rev-parse", "--short=7", MERGE_HEAD])?,
    };
    Ok(Some(Merging {
        settled: settled.collect(),
        other,
        left,
    }))
}

pub fn has_marks(text: &str) -> bool {
    let is_a_mark = |line: &str| MARKS.iter().any(|mark| line.starts_with(mark));
    text.lines().any(is_a_mark)
}

fn place_of(file: &Path) -> Option<(&Path, &str)> {
    Some((file.parent()?, file.file_name()?.to_str()?))
}

fn is_unmerged(folder: &Path, name: &str) -> bool {
    let asked = ["ls-files", "--unmerged", "-z", "--", name];
    let found = Git::at(folder).literal().run(&asked);
    found.is_ok_and(|listing| !listing.is_empty())
}

fn is_being_written(folder: &Path) -> bool {
    let own = repo::open(folder).and_then(|repo| repo::git_dir(&repo));
    own.is_ok_and(|own| own.join(INDEX_LOCK).exists())
}

pub fn is_parted(file: &Path) -> bool {
    let Some((folder, name)) = place_of(file) else {
        return false;
    };
    let until = Instant::now() + WAITS_FOR_GIT;
    loop {
        let goes_on = is_being_written(folder);
        if is_unmerged(folder, name) {
            return true;
        }
        if !goes_on || Instant::now() >= until {
            return false;
        }
        thread::sleep(LOOKS_EVERY);
    }
}

pub fn settle(file: &Path) -> Result<Settled, GitError> {
    let place = place_of(file);
    let (folder, name) = place.ok_or_else(|| GitError::InvalidPath(file.display().to_string()))?;
    if !is_unmerged(folder, name) {
        return Ok(Settled::NotAsked);
    }
    let text = fs::read(file).unwrap_or_default();
    if has_marks(&String::from_utf8_lossy(&text)) {
        return Ok(Settled::HasMarks);
    }
    let add = ["add", "-A", "--", name];
    Git::at(folder).literal().run(&add)?;
    Ok(Settled::Told)
}

pub fn take_a_side(root: &Path, path: &str, side: Side) -> Result<(), GitError> {
    let root = repo::worktree(root)?;
    let path = repo::relative(path)?;
    let git = Git::at(&root).literal();
    let left = left_in(&git)?;
    let parted = left.iter().find(|parted| parted.path == path);
    let sides = parted.map(|parted| parted.sides).ok_or(GitError::Stale)?;
    if !sides.has(side) {
        git.run(&["rm", "--quiet", "--force", "--ignore-unmatch", "--", path])?;
        return Ok(());
    }
    let which = match side {
        Side::Ours => "--ours",
        Side::Theirs => "--theirs",
    };
    git.run(&["checkout", which, "--", path])?;
    git.run(&["add", "-A", "--", path])?;
    Ok(())
}

fn takes_what_was_written_since(root: &Path) -> Result<(), GitError> {
    let settled = merging(root)?.map(|open| open.settled).unwrap_or_default();
    let is_of_the_merge = |file: &FileStatus| {
        let came_with_it = file.staged.is_some() || settled.contains(&file.path);
        came_with_it && file.unstaged.is_some() && !root.join(&file.path).is_dir()
    };
    let files = snapshot::snapshot(root)?.files.into_iter();
    for file in files.filter(is_of_the_merge) {
        let text = fs::read(root.join(&file.path)).unwrap_or_default();
        if has_marks(&String::from_utf8_lossy(&text)) {
            return Err(GitError::Conflicted(file.path));
        }
        let add = ["add", "-A", "--", &file.path];
        Git::at(root).literal().run(&add)?;
    }
    Ok(())
}

pub fn finish_merging(root: &Path) -> Result<String, GitError> {
    let root = repo::worktree(root)?;
    let git = Git::at(&root);
    if let Some(first) = left_in(&git)?.into_iter().next() {
        return Err(GitError::Conflicted(first.path));
    }
    if !under_way(&root)? {
        return Err(GitError::Stale);
    }
    takes_what_was_written_since(&root)?;
    let limit = Limit::of(COMMIT_LIMIT);
    match git.runs_within(&FINISH, &limit) {
        Ok(()) => short_head(&git),
        Err(GitError::TimedOut(_)) if !under_way(&root)? => short_head(&git),
        Err(GitError::TimedOut(_)) => Err(GitError::CommitStopped(limit.length())),
        Err(other) => Err(other),
    }
}

pub fn give_up_merging(root: &Path) -> Result<(), GitError> {
    let root = repo::worktree(root)?;
    if under_way(&root)? {
        Git::at(&root).run(&["merge", "--abort"])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_side_is_named_by_the_words_of_the_merge() {
        for (words, name) in [
            ("Merge branch 'main' into splits\n", Some("main")),
            (
                "Merge remote-tracking branch 'origin/main'\n",
                Some("origin/main"),
            ),
            ("Merge commit '1f2e3d4'", Some("1f2e3d4")),
            ("Our own words", None),
            ("", None),
        ] {
            assert_eq!(named(words), name, "{words}");
        }
    }

    #[test]
    fn a_file_is_told_by_who_still_has_it() {
        let listing = [
            "100644 aa 1\tboth.rs",
            "100644 bb 2\tboth.rs",
            "100644 cc 3\tboth.rs",
            "100644 aa 1\tmine only.rs",
            "100644 bb 2\tmine only.rs",
            "100644 cc 3\ttheirs.rs",
            "100644 aa 1\tgone.rs",
        ]
        .join("\0");
        let found = staged(listing.as_bytes());
        let found: Vec<(&str, Sides)> = found.iter().map(|it| (&*it.path, it.sides)).collect();
        let wanted = [
            ("both.rs", Sides::Both),
            ("gone.rs", Sides::Nobody),
            ("mine only.rs", Sides::OnlyOurs),
            ("theirs.rs", Sides::OnlyTheirs),
        ];
        assert_eq!(found, wanted);
    }
}
