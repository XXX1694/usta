use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gix::refs::TargetRef;

use super::commit::CommitId;
use crate::error::GitError;
use crate::repo;
use crate::snapshot;

const BRANCHES: &str = "refs/heads/";
const SERVERS: &str = "refs/remotes/";
const TAGS: &str = "refs/tags/";
pub(super) const ORIGIN: &str = "origin/";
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
    pub copy: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Refs {
    pub(super) names: Vec<Name>,
    pub(super) head: Option<CommitId>,
    pub(super) unborn: Option<String>,
    pub(super) trunk: Option<String>,
    pub(super) shallow: Vec<CommitId>,
    servers: HashMap<String, usize>,
    copied: HashSet<String>,
}

struct Checkout {
    folder: PathBuf,
    branch: Option<String>,
    head: Option<CommitId>,
}

impl Refs {
    pub(super) fn told(names: Vec<Name>, trunk: Option<String>) -> Self {
        let head = names.iter().find(|name| name.here).map(|name| name.at);
        let mut refs = Refs {
            names,
            head,
            trunk,
            ..Refs::default()
        };
        refs.learn_copies();
        refs
    }

    pub(super) fn read(repo: &gix::Repository) -> Result<Self, GitError> {
        let head = repo.head()?;
        let unborn = head.is_unborn().then(|| repo::branch(repo)).transpose()?;
        let mut refs = Refs {
            names: named(repo)?,
            head: head.id().map(|id| CommitId(id.detach())),
            unborn: unborn.flatten(),
            trunk: snapshot::default_branch_in(repo)?,
            shallow: shallow(repo)?,
            ..Refs::default()
        };
        refs.find_copies(repo);
        refs.learn_copies();
        let folder = repo::root(repo)?;
        for other in checkouts(repo)? {
            if other.folder != folder {
                refs.check_out(other, false);
            }
        }
        refs.check_out(
            Checkout {
                folder,
                branch: repo::branch(repo)?,
                head: refs.head,
            },
            true,
        );
        Ok(refs)
    }

    pub(super) fn has_server(&self) -> bool {
        self.names.iter().any(|name| name.kind == NameKind::Server)
    }

    pub(super) fn has_only_origin(&self) -> bool {
        let mut names = self.names.iter();
        names.all(|name| name.kind != NameKind::Server || is_of_origin(&name.text))
    }

    pub(super) fn tips(&self) -> impl Iterator<Item = CommitId> + '_ {
        self.names.iter().map(|name| name.at).chain(self.head)
    }

    pub(super) fn copy_of(&self, name: &Name) -> Option<&Name> {
        let at = self.servers.get(name.copy.as_ref()?)?;
        self.names.get(*at)
    }

    pub(super) fn is_a_copy(&self, server: &Name) -> bool {
        self.copied.contains(&server.text)
    }

    pub(super) fn checked_out(&self) -> impl Iterator<Item = CommitId> + '_ {
        let folders = self.names.iter().filter(|name| name.folder.is_some());
        self.head.into_iter().chain(folders.map(|name| name.at))
    }

    fn learn_copies(&mut self) {
        let names = self.names.iter().enumerate();
        let servers = names.filter(|(_, name)| name.kind == NameKind::Server);
        self.servers = servers.map(|(at, name)| (name.text.clone(), at)).collect();
        self.copied = self
            .names
            .iter()
            .filter_map(|name| name.copy.clone())
            .collect();
    }

    fn find_copies(&mut self, repo: &gix::Repository) {
        let texts = |kind: NameKind| -> HashSet<String> {
            let names = self.names.iter().filter(|name| name.kind == kind);
            names.map(|name| name.text.clone()).collect()
        };
        let (branches, servers) = (texts(NameKind::Branch), texts(NameKind::Server));
        let is_taken = |own: &str| branches.contains(own) || self.trunk.as_deref() == Some(own);
        let copy = |branch: &str| {
            let followed = followed(repo, branch).filter(|name| servers.contains(name));
            let namesake = |name: &String| without_server(name) == branch;
            followed
                .clone()
                .filter(namesake)
                .or_else(|| Some(format!("{ORIGIN}{branch}")).filter(|name| servers.contains(name)))
                .or_else(|| followed.filter(|name| !is_taken(without_server(name))))
        };
        let copies: Vec<Option<String>> = self
            .names
            .iter()
            .map(|name| (name.kind == NameKind::Branch).then(|| copy(&name.text))?)
            .collect();
        for (name, copy) in self.names.iter_mut().zip(copies) {
            name.copy = copy;
        }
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
        let Some(at) = place.head else {
            return;
        };
        let (kind, text) = match place.branch {
            Some(branch) => (NameKind::Branch, branch),
            None => {
                let called = place.folder.file_name().unwrap_or_default();
                (NameKind::Detached, called.to_string_lossy().into_owned())
            }
        };
        self.names.push(Name {
            kind,
            text,
            at,
            folder: Some(place.folder),
            here,
            copy: None,
        });
    }
}

fn named(repo: &gix::Repository) -> Result<Vec<Name>, GitError> {
    let mut found = Vec::new();
    for reference in repo.references()?.all()? {
        let Ok(mut reference) = reference else {
            continue;
        };
        if matches!(reference.target(), TargetRef::Symbolic(_)) {
            continue;
        }
        let full = repo::text(reference.name().as_bstr());
        let Some((kind, text)) = kind_of(&full) else {
            continue;
        };
        if let Ok(id) = reference.peel_to_id() {
            let name = Name {
                kind,
                text: text.to_owned(),
                at: CommitId(id.detach()),
                folder: None,
                here: false,
                copy: None,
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

fn followed(repo: &gix::Repository, branch: &str) -> Option<String> {
    let full: gix::refs::FullName = format!("{BRANCHES}{branch}").try_into().ok()?;
    let fetch = gix::remote::Direction::Fetch;
    let name = repo.branch_remote_tracking_ref_name(full.as_ref(), fetch)?;
    let name = repo::text(name.ok()?.as_bstr());
    name.strip_prefix(SERVERS).map(str::to_owned)
}

pub(super) fn is_of_origin(server: &str) -> bool {
    server.starts_with(ORIGIN)
}

fn without_server(name: &str) -> &str {
    name.split_once('/').map_or(name, |(_, own)| own)
}

fn shallow(repo: &gix::Repository) -> Result<Vec<CommitId>, GitError> {
    let cut = repo.shallow_commits()?;
    Ok(cut.map_or_else(Vec::new, |cut| cut.iter().map(|id| CommitId(*id)).collect()))
}
