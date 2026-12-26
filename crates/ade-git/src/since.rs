use std::path::Path;

use ade_core::forge::{Commit, named};

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

const NOTHING_COMMITTED: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const HEAD: &str = "HEAD";
const SHORTEST: usize = 7;

pub fn stands_at(root: &Path) -> Option<String> {
    let repo = repo::open(root).ok()?;
    let head = repo.rev_parse_single(HEAD).ok();
    Some(head.map_or_else(|| NOTHING_COMMITTED.to_owned(), |head| head.to_string()))
}

pub fn is_in_the_history(root: &Path, sha: &str) -> bool {
    let is_a_name = sha.len() >= SHORTEST && sha.bytes().all(|byte| byte.is_ascii_hexdigit());
    let asks = ["merge-base", "--is-ancestor", sha, HEAD];
    is_a_name && Git::at(root).succeeds(&asks).unwrap_or_default()
}

pub(crate) fn where_it_left(git: &Git<'_>, base: &str) -> Result<String, GitError> {
    let theirs = format!("refs/remotes/origin/{base}");
    let is_there = git.succeeds(&["rev-parse", "--quiet", "--verify", &theirs])?;
    Ok(match is_there {
        true => theirs,
        false => format!("refs/heads/{base}"),
    })
}

pub fn subjects_since(root: &Path, base: &str, most: usize) -> Result<Vec<String>, GitError> {
    let git = Git::at(root);
    let from = where_it_left(&git, base)?;
    let (count, range) = (format!("--max-count={most}"), format!("{from}..HEAD"));
    let asks = ["log", "--no-merges", "--format=%s", &count, &range, "--"];
    let told = String::from_utf8_lossy(&git.run(&asks)?).into_owned();
    let mut subjects: Vec<String> = told.lines().map(ToOwned::to_owned).collect();
    subjects.reverse();
    Ok(subjects)
}

pub fn newer_there(root: &Path, most: usize) -> Result<Vec<Commit>, GitError> {
    let count = format!("--max-count={most}");
    let asks = [
        "log",
        "-z",
        "--format=%h%x1f%s%x1f%an",
        &count,
        "HEAD..@{upstream}",
        "--",
    ];
    let told = String::from_utf8_lossy(&Git::at(root).run(&asks)?).into_owned();
    let commits = told.split('\0').filter_map(|commit| {
        let mut parts = commit.trim().splitn(3, '\u{1f}');
        Some(Commit {
            sha: parts.next().filter(|sha| !sha.is_empty())?.to_owned(),
            title: named(parts.next()?),
            author: named(parts.next()?),
        })
    });
    Ok(commits.collect())
}

pub fn paths_since(root: &Path, commit: &str) -> Result<Vec<String>, GitError> {
    let commit = repo::revision(commit)?;
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let names = [
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        commit,
        HEAD,
        "--",
    ];
    let told = Git::at(&root).run(&names)?;
    let told = String::from_utf8_lossy(&told);
    let paths = told.split('\0').filter(|path| !path.is_empty());
    Ok(paths.map(ToOwned::to_owned).collect())
}
