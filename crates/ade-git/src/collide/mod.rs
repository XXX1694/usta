mod made;
mod nowhere;
mod room;
mod trial;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::diff::Stamp;
use crate::error::GitError;
use crate::foresight::names_in;
use crate::repo;
use crate::run::Git;
use crate::snapshot::{self, FileStatus};

pub use nowhere::commits_sent_nowhere;
pub use trial::{Met, Trial};

const HEAD: &str = "HEAD";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    root: PathBuf,
    common: PathBuf,
    head: String,
    base: String,
    is_on_the_trunk: bool,
    committed: BTreeSet<String>,
    loose: BTreeMap<String, Option<Stamp>>,
}

impl Held {
    pub fn of(
        root: &Path,
        statuses: &[FileStatus],
        since: Option<&str>,
    ) -> Result<Option<Self>, GitError> {
        let repo = repo::open(root)?;
        let Some(head) = repo.head()?.id().map(|id| id.detach().to_string()) else {
            return Ok(None);
        };
        let root = repo::root(&repo)?;
        let (base, is_on_the_trunk) = began_at(&repo, &root, &head, since)?;
        let committed = match base == head {
            true => BTreeSet::new(),
            false => written_between(&root, &base, &head)?,
        };
        Ok(Some(Self {
            common: repo::common_dir(&repo)?,
            loose: loose_in(&root, statuses),
            root,
            head,
            base,
            is_on_the_trunk,
            committed,
        }))
    }

    pub fn is_empty(&self) -> bool {
        self.committed.is_empty() && self.loose.is_empty()
    }

    fn holds(&self, path: &str) -> bool {
        self.committed.contains(path) || self.loose.contains_key(path)
    }

    fn files(&self) -> impl Iterator<Item = &String> {
        self.committed.iter().chain(self.loose.keys())
    }

    fn shared_with(&self, other: &Self) -> BTreeSet<String> {
        let shared = self.files().filter(|path| other.holds(path));
        shared.cloned().collect()
    }

    fn is_another_copy_than(&self, other: &Self) -> bool {
        self.common == other.common && self.root != other.root
    }
}

fn began_at(
    repo: &gix::Repository,
    root: &Path,
    head: &str,
    since: Option<&str>,
) -> Result<(String, bool), GitError> {
    let trunk = snapshot::default_branch_in(repo)?;
    let is_on_it = trunk.is_some() && repo::branch(repo)? == trunk;
    let mut known: Vec<String> = Vec::new();
    if let Some(trunk) = &trunk {
        let ours = format!("refs/heads/{trunk}");
        let theirs = format!("refs/remotes/origin/{trunk}");
        for name in [(!is_on_it).then_some(ours), Some(theirs)] {
            let there = |name: &String| repo.try_find_reference(name.as_str());
            if let Some(name) = name
                && there(&name)?.is_some()
            {
                known.push(name);
            }
        }
    }
    if known.is_empty() || is_on_it {
        known.push(repo::revision(since.unwrap_or(head))?.to_owned());
    }
    let mut asks = vec!["merge-base", HEAD];
    asks.extend(known.iter().map(String::as_str));
    let told = Git::at(root).output(&asks)?;
    let told = String::from_utf8_lossy(&told.stdout).into_owned();
    let found = told.lines().next().unwrap_or(head);
    Ok((found.to_owned(), is_on_it))
}

fn written_between(root: &Path, base: &str, head: &str) -> Result<BTreeSet<String>, GitError> {
    let asks = [
        "diff-tree",
        "-r",
        "-z",
        "--no-renames",
        "--name-only",
        base,
        head,
    ];
    let told = Git::at(root).run(&asks)?;
    Ok(names_in(&told).into_iter().collect())
}

fn loose_in(root: &Path, statuses: &[FileStatus]) -> BTreeMap<String, Option<Stamp>> {
    let paths = statuses.iter().flat_map(|status| {
        let before = status.old_path.as_deref();
        before.into_iter().chain([status.path.as_str()])
    });
    paths
        .filter(|path| !root.join(path).is_dir())
        .map(|path| (path.to_owned(), Stamp::of(&root.join(path))))
        .collect()
}
