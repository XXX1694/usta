use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;

use crate::error::GitError;
use crate::foresight::{changed, names_in};
use crate::run::{Git, args};

const AT_ONCE: usize = 200;
const LOOSE: [&str; 4] = ["ls-files", "-z", "--others", "--exclude-standard"];
const HIDDEN: [&str; 5] = [
    "ls-files",
    "-z",
    "--others",
    "--ignored",
    "--exclude-standard",
];
const SKIPPED: char = 'S';

pub(crate) fn refuse_early(root: &Path, comes: &str, forwards: bool) -> Result<(), GitError> {
    let git = Git::at(root);
    let added = changed(&git, "A", "HEAD", comes)?;
    let standing = what_stands(root, &added);
    let private = listed(root, &HIDDEN, &standing)?;
    if !private.is_empty() {
        return Err(GitError::InTheWay(private));
    }
    let brought: HashSet<String> = changed(&git, "ACDMT", "HEAD", comes)?.into_iter().collect();
    git.output(&["update-index", "-q", "--refresh"])?;
    let mut edits = listed(root, &LOOSE, &standing)?;
    let unstaged = names_in(&git.run(&["diff-files", "--name-only", "-z"])?);
    edits.extend(unstaged.into_iter().filter(|path| brought.contains(path)));
    edits.extend(unseen_edits(&git, root, |path| brought.contains(path))?);
    if forwards {
        edits.extend(staged_where_they_come(&git, &added)?);
    } else {
        let staged = ["diff-index", "--cached", "--name-only", "-z", "HEAD"];
        edits.extend(names_in(&git.run(&staged)?));
    }
    if edits.is_empty() {
        Ok(())
    } else {
        Err(GitError::EditsInTheWay(edits))
    }
}

pub(crate) fn ignored_where_it_comes(root: &Path, comes: &str) -> Result<Vec<String>, GitError> {
    let added = changed(&Git::at(root), "A", "HEAD", comes)?;
    listed(root, &HIDDEN, &what_stands(root, &added))
}

fn staged_where_they_come(git: &Git<'_>, added: &[String]) -> Result<Vec<String>, GitError> {
    let list = [
        "diff-index",
        "--cached",
        "--name-only",
        "--diff-filter=A",
        "-z",
        "HEAD",
    ];
    let staged = names_in(&git.run(&list)?);
    let come: HashSet<String> = added.iter().map(|path| path.to_lowercase()).collect();
    let above: HashSet<&str> = come.iter().flat_map(|path| folders_of(path)).collect();
    let meets = |path: &String| {
        let path = path.to_lowercase();
        come.contains(&path)
            || above.contains(path.as_str())
            || folders_of(&path).any(|folder| come.contains(folder))
    };
    Ok(staged.into_iter().filter(meets).collect())
}

fn folders_of(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(at, _)| &path[..at])
}

fn listed(root: &Path, list: &[&str], paths: &[String]) -> Result<Vec<String>, GitError> {
    let git = Git::at(root).literal();
    let mut found = Vec::new();
    for some in paths.chunks(AT_ONCE) {
        let some: Vec<&str> = some.iter().map(String::as_str).collect();
        found.extend(names_in(&git.run(&args(&[list, &["--"], &some]))?));
    }
    Ok(found)
}

pub(crate) fn unseen_edits(
    git: &Git<'_>,
    root: &Path,
    concerns: impl Fn(&str) -> bool,
) -> Result<Vec<String>, GitError> {
    let mut edits = Vec::new();
    for line in names_in(&git.run(&["ls-files", "-v", "-z"])?) {
        let Some((flag, path)) = line.split_once(' ') else {
            continue;
        };
        let is_unseen = flag.starts_with(|flag: char| flag.is_lowercase() || flag == SKIPPED);
        if !is_unseen || !concerns(path) || fs::symlink_metadata(root.join(path)).is_err() {
            continue;
        }
        let here = git.text(&["hash-object", "--", path]);
        let known = git.text(&["rev-parse", "--verify", &format!(":{path}")]);
        if !matches!((here, known), (Ok(here), Ok(known)) if here == known) {
            edits.push(path.to_owned());
        }
    }
    Ok(edits)
}

fn what_stands(root: &Path, added: &[String]) -> Vec<String> {
    let met: BTreeSet<String> = added
        .iter()
        .filter_map(|path| what_stands_at(root, path))
        .map(|path| as_on_disk(root, path))
        .collect();
    met.into_iter().collect()
}

fn what_stands_at<'a>(root: &Path, path: &'a str) -> Option<&'a str> {
    if fs::symlink_metadata(root.join(path)).is_ok() {
        return Some(path);
    }
    let mut above = path;
    while let Some((folder, _)) = above.rsplit_once('/') {
        if let Ok(found) = fs::symlink_metadata(root.join(folder)) {
            return (!found.is_dir()).then_some(folder);
        }
        above = folder;
    }
    None
}

fn as_on_disk(root: &Path, path: &str) -> String {
    let mut real = String::new();
    for part in path.split('/') {
        let name = name_in(&root.join(&real), part);
        if !real.is_empty() {
            real.push('/');
        }
        real.push_str(&name);
    }
    real
}

fn name_in(folder: &Path, part: &str) -> String {
    let names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    let is_same = |name: &&String| name.to_lowercase() == part.to_lowercase();
    match names.iter().any(|name| name == part) {
        true => part.to_owned(),
        false => names
            .iter()
            .find(is_same)
            .cloned()
            .unwrap_or_else(|| part.to_owned()),
    }
}
