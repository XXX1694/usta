use std::path::{Path, PathBuf};

use super::commit::CommitId;
use crate::error::GitError;
use crate::repo;

const BRANCHES: &str = "refs/heads/";
const SERVERS: &str = "refs/remotes/";
const TAGS: &str = "refs/tags/";
const SERVER_HEAD: &str = "/HEAD";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NameKind {
    Branch,
    Server,
    Tag,
    Detached,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub kind: NameKind,
    pub text: String,
    pub at: CommitId,
    pub folder: Option<PathBuf>,
    pub here: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Refs {
    pub(super) names: Vec<Name>,
    pub(super) head: Option<CommitId>,
    pub(super) branch: Option<String>,
    pub(super) upstream: Option<CommitId>,
    pub(super) shallow: Vec<CommitId>,
}

struct Checkout {
    folder: PathBuf,
    branch: Option<String>,
    head: Option<CommitId>,
}

impl Refs {
    pub(super) fn read(repo: &gix::Repository) -> Result<Self, GitError> {
        let mut refs = Refs {
            names: named(repo)?,
            head: repo.head()?.id().map(|id| CommitId(id.detach())),
            branch: repo::branch(repo)?,
            upstream: upstream(repo)?,
            shallow: shallow(repo)?,
        };
        let folder = repo::root(repo)?;
        for other in checkouts(repo)? {
            if other.folder != folder {
                refs.check_out(other, false);
            }
        }
        refs.check_out(
            Checkout {
                folder,
                branch: refs.branch.clone(),
                head: refs.head,
            },
            true,
        );
        Ok(refs)
    }

    pub(super) fn has_server(&self) -> bool {
        self.names.iter().any(|name| name.kind == NameKind::Server)
    }

    pub(super) fn tips(&self) -> impl Iterator<Item = CommitId> + '_ {
        self.names.iter().map(|name| name.at).chain(self.head)
    }

    fn check_out(&mut self, place: Checkout, here: bool) {
        let branch = place.branch.as_deref();
        let known = self
            .names
            .iter_mut()
            .find(|name| name.kind == NameKind::Branch && Some(name.text.as_str()) == branch);
        if let Some(name) = known {
            name.folder = Some(place.folder);
            name.here = here;
            return;
        }
        if let (None, Some(at)) = (branch, place.head) {
            let called = place.folder.file_name().unwrap_or_default();
            self.names.push(Name {
                kind: NameKind::Detached,
                text: called.to_string_lossy().into_owned(),
                at,
                folder: Some(place.folder),
                here,
            });
        }
    }
}

fn named(repo: &gix::Repository) -> Result<Vec<Name>, GitError> {
    let mut found = Vec::new();
    for reference in repo.references()?.all()?.peeled()? {
        let Ok(reference) = reference else {
            continue;
        };
        let full = repo::text(reference.name().as_bstr());
        let Some((kind, text)) = kind_of(&full) else {
            continue;
        };
        if let Some(id) = reference.try_id() {
            let name = Name {
                kind,
                text: text.to_owned(),
                at: CommitId(id.detach()),
                folder: None,
                here: false,
            };
            found.push((full, name));
        }
    }
    found.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(found.into_iter().map(|(_, name)| name).collect())
}

fn kind_of(full: &str) -> Option<(NameKind, &str)> {
    if let Some(name) = full.strip_prefix(BRANCHES) {
        return Some((NameKind::Branch, name));
    }
    if let Some(name) = full.strip_prefix(SERVERS) {
        return (!name.ends_with(SERVER_HEAD)).then_some((NameKind::Server, name));
    }
    full.strip_prefix(TAGS).map(|name| (NameKind::Tag, name))
}

fn checkouts(repo: &gix::Repository) -> Result<Vec<Checkout>, GitError> {
    let main = repo.main_repo()?;
    let mut found: Vec<Checkout> = checkout(&main, main.workdir()).into_iter().collect();
    for proxy in main.worktrees()? {
        if proxy.is_prunable() {
            continue;
        }
        let folder = proxy.base().ok();
        if let Ok(linked) = proxy.into_repo_with_possibly_inaccessible_worktree() {
            found.extend(checkout(&linked, folder.as_deref()));
        }
    }
    Ok(found)
}

fn checkout(repo: &gix::Repository, folder: Option<&Path>) -> Option<Checkout> {
    let folder = folder?.canonicalize().ok()?;
    let head = repo.head().ok()?;
    Some(Checkout {
        folder,
        branch: repo::branch(repo).ok()?,
        head: head.id().map(|id| CommitId(id.detach())),
    })
}

fn upstream(repo: &gix::Repository) -> Result<Option<CommitId>, GitError> {
    let Some(branch) = repo.head_ref()? else {
        return Ok(None);
    };
    let Some(Ok(name)) = branch.remote_tracking_ref_name(gix::remote::Direction::Fetch) else {
        return Ok(None);
    };
    let Some(mut found) = repo.try_find_reference(name.as_ref())? else {
        return Ok(None);
    };
    Ok(Some(CommitId(found.peel_to_id()?.detach())))
}

fn shallow(repo: &gix::Repository) -> Result<Vec<CommitId>, GitError> {
    let cut = repo.shallow_commits()?;
    Ok(cut.map_or_else(Vec::new, |cut| cut.iter().map(|id| CommitId(*id)).collect()))
}
