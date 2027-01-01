use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use super::LIMIT;
use crate::error::GitError;
use crate::foresight::{changed, names_in};
use crate::limit::Limit;
use crate::repo;
use crate::run::Git;

const SCRIPT: &str = include_str!("back.sh");
const NOT_NOW: [Option<i32>; 2] = [Some(1), Some(75)];

pub(crate) fn takes_back(
    git: &Git<'_>,
    (merged, head): (&str, &str),
    merging: Option<&str>,
    brought: &str,
    log_began_at: Option<u64>,
) -> Result<bool, GitError> {
    let new = changed(git, "A", merged, head)?;
    let bridge = match new.is_empty() {
        true => head.to_owned(),
        false => without(git, head, &new)?,
    };
    let outside = outside_of_a_sparse_checkout(git, &new)?;
    let (outside, inside): (Vec<String>, Vec<String>) =
        new.into_iter().partition(|path| outside.contains(path));
    let new = kept_as(git, "back.new", &listed(&inside))?;
    let outside = kept_as(git, "back.outside", &listed(&outside))?;
    let brought = kept_as(git, "back.brought", brought.as_bytes())?;
    let merging = merging.unwrap_or_default();
    let mark = kept_as(git, "back.mark", b"held by Usta\n")?;
    let since = log_began_at.map(|began| began.to_string());
    let since = since.as_deref().unwrap_or_default();
    let given = [
        merged, &bridge, head, merging, &new, &outside, &brought, &mark, since,
    ];
    let output = git.script(SCRIPT, &given, &Limit::of(LIMIT));
    lets_go(&own_file(git, "../index.lock")?, Path::new(&mark));
    let output = output?;
    match output.status.code() {
        Some(0) => Ok(true),
        code if NOT_NOW.contains(&code) => Ok(false),
        _ => Err(crate::run::failure(&["merge", "--abort"], &output)),
    }
}

pub(super) fn lets_go(lock: &Path, mark: &Path) {
    let same = |path: &Path| {
        let found = fs::symlink_metadata(path).ok()?;
        Some((found.dev(), found.ino()))
    };
    if same(mark).is_some() && same(lock) == same(mark) {
        let _ = fs::remove_file(lock);
    }
}

pub(super) fn outside_of_a_sparse_checkout(
    git: &Git<'_>,
    paths: &[String],
) -> Result<HashSet<String>, GitError> {
    if paths.is_empty() || !git.is_on("core.sparseCheckout")? {
        return Ok(HashSet::new());
    }
    let rules = ["sparse-checkout", "check-rules", "-z"];
    let inside: HashSet<String> = match git.answer(&rules, &listed(paths)) {
        Ok(inside) => names_in(&inside).into_iter().collect(),
        Err(_) => return Ok(HashSet::new()),
    };
    let is_outside = |path: &&String| !inside.contains(*path);
    Ok(paths.iter().filter(is_outside).cloned().collect())
}

fn without(git: &Git<'_>, tree: &str, paths: &[String]) -> Result<String, GitError> {
    let place = own_file(git, "bridge.index")?;
    let _ = fs::remove_file(place.with_extension("index.lock"));
    let draft = Git::at(git.dir()).with("GIT_INDEX_FILE", repo::utf8(&place)?);
    let leaves = ["update-index", "--force-remove", "-z", "--stdin"];
    let made = draft
        .run(&["read-tree", tree])
        .and_then(|_| draft.answer(&leaves, &listed(paths)))
        .and_then(|_| draft.text(&["write-tree"]));
    let _ = fs::remove_file(&place);
    made
}

fn listed(paths: &[String]) -> Vec<u8> {
    paths
        .iter()
        .flat_map(|path| path.bytes().chain([0]))
        .collect()
}

fn kept_as(git: &Git<'_>, name: &str, text: &[u8]) -> Result<String, GitError> {
    let place = own_file(git, name)?;
    fs::write(&place, text)?;
    Ok(repo::utf8(&place)?.to_owned())
}

fn own_file(git: &Git<'_>, name: &str) -> Result<PathBuf, GitError> {
    let folder = git.text(&["rev-parse", "--absolute-git-dir"])?;
    let folder = Path::new(&folder).join("usta");
    fs::create_dir_all(&folder)?;
    Ok(folder.join(name))
}
