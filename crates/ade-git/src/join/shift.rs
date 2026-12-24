use std::fs::{self, File};
use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::foresight::{changed, names_in};
use crate::limit::Limit;
use crate::repo;
use crate::run::Git;

const DRAFT: &str = "usta/shift.index";
const LIST: &str = "usta/shift.list";

#[derive(Debug, Default)]
pub(crate) struct Shifted {
    pub(crate) in_the_way: Vec<String>,
    pub(crate) unwritten: Option<GitError>,
}

pub(crate) fn can_shift(git: &Git<'_>, from: &str, to: &str) -> Result<bool, GitError> {
    git.output(&["update-index", "-q", "--refresh"])?;
    let tries = git.output(&["read-tree", "-n", "-m", "-u", from, to])?;
    Ok(tries.status.success())
}

pub(crate) fn shift(
    git: &Git<'_>,
    (from, to): (&str, &str),
    limit: &Limit,
) -> Result<Shifted, GitError> {
    let new = changed(git, "A", from, to)?;
    if new.is_empty() || git.is_on("core.sparseCheckout")? {
        git.runs_within(&["read-tree", "-m", "-u", from, to], limit)?;
        return Ok(Shifted::default());
    }
    let bridge = without(git, to, &new)?;
    git.runs_within(&["read-tree", "-m", "-u", from, &bridge], limit)?;
    git.run(&["read-tree", "-m", &bridge, to])?;
    let unwritten = write_beside_others(git, new.clone(), limit)?;
    git.output(&["update-index", "-q", "--refresh"])?;
    let differs = names_in(&git.run(&["diff-files", "--name-only", "-z"])?);
    let stands = |path: &String| exists(git, path) && differs.contains(path);
    Ok(Shifted {
        in_the_way: new.into_iter().filter(stands).collect(),
        unwritten,
    })
}

fn exists(git: &Git<'_>, path: &str) -> bool {
    fs::symlink_metadata(git.dir().join(path)).is_ok()
}

fn write_beside_others(
    git: &Git<'_>,
    mut waiting: Vec<String>,
    limit: &Limit,
) -> Result<Option<GitError>, GitError> {
    let list = own_file(git, LIST)?;
    let mut refused = None;
    while !waiting.is_empty() {
        fs::write(&list, format!("{}\0", waiting.join("\0")))?;
        let writes = ["checkout-index", "--quiet", "-z", "--stdin"];
        let written = git.reads_within(&writes, File::open(&list)?, limit);
        let before = waiting.len();
        waiting.retain(|path| !exists(git, path));
        match written {
            Ok(()) => break,
            Err(error) => refused = Some(error),
        }
        if waiting.len() == before {
            waiting.remove(0);
        }
    }
    let _ = fs::remove_file(&list);
    Ok(refused)
}

fn without(git: &Git<'_>, tree: &str, paths: &[String]) -> Result<String, GitError> {
    let place = own_file(git, DRAFT)?;
    let draft = Git::at(git.dir()).with("GIT_INDEX_FILE", repo::utf8(&place)?);
    let list = format!("{}\0", paths.join("\0"));
    let leaves = ["update-index", "--force-remove", "-z", "--stdin"];
    let made = draft
        .run(&["read-tree", tree])
        .and_then(|_| draft.answer(&leaves, list.as_bytes()))
        .and_then(|_| draft.text(&["write-tree"]));
    let _ = fs::remove_file(&place);
    made
}

fn own_file(git: &Git<'_>, name: &str) -> Result<PathBuf, GitError> {
    let folder = git.text(&["rev-parse", "--absolute-git-dir"])?;
    let place = Path::new(&folder).join(name);
    if let Some(above) = place.parent() {
        fs::create_dir_all(above)?;
    }
    Ok(place)
}
