use std::path::Path;
use std::sync::Arc;

use ade_core::DiffStat;
use ade_core::forge::{Kind, Repo};
use ade_git::{
    Elsewhere, FileDiff, FileStatus, GitError, Halfway, Made, Merging, Seen, Since, Snapshot,
    commits_made,
};
use ade_words as say;

use crate::commits::Server;

const DETACHED: &str = "detached";
const ORIGIN: &str = "origin/";
const MOST_MADE: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Review {
    Conflicts,
    Uncommitted,
    ReadyToMerge,
    Clean,
}

impl Review {
    pub fn label(self) -> &'static str {
        match self {
            Review::Conflicts => say::cockpit::conflicts(),
            Review::Uncommitted => say::cockpit::uncommitted(),
            Review::ReadyToMerge => say::cockpit::ready_to_merge(),
            Review::Clean => say::cockpit::nothing_to_merge(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitView {
    pub snapshot: Snapshot,
    pub files: Vec<FileDiff>,
    pub base: Option<String>,
    pub unmerged: u32,
    pub remote: bool,
    pub server: Option<&'static str>,
    pub repo: Option<Repo>,
    pub under_way: Option<Halfway>,
    pub merging: Option<Arc<Merging>>,
    pub made: Vec<Made>,
    pub earlier: Vec<Made>,
}

fn is_on_a_copy_of_its_own(snapshot: &Snapshot) -> bool {
    let branch = snapshot.branch.as_ref();
    let own = branch.map(|branch| format!("{ORIGIN}{branch}"));
    own.is_some() && snapshot.upstream == own
}

fn made(root: &Path, snapshot: &Snapshot, base: Option<&str>) -> (Vec<Made>, Vec<Made>) {
    if snapshot.head.is_none() {
        return (Vec::new(), Vec::new());
    }
    let base = base.filter(|base| snapshot.branch.as_deref() != Some(base));
    let is_unsent = is_on_a_copy_of_its_own(snapshot) && snapshot.ahead > 0;
    let since = match base {
        _ if is_unsent => Since::TheServer,
        Some(base) => Since::Base(base),
        None => Since::Ever,
    };
    let mut made = commits_made(root, since, MOST_MADE).unwrap_or_default();
    let told = match since {
        Since::Ever => made.len().min(1),
        _ => made.len(),
    };
    let earlier = made.split_off(told);
    (made, earlier)
}

impl GitView {
    pub(crate) fn read(root: &Path) -> Result<Self, GitError> {
        let mut snapshot = ade_git::snapshot(root)?;
        let files = ade_git::changes(root)?;
        snapshot.elsewhere = Elsewhere::after_the_files(root, &snapshot.elsewhere);
        let base = ade_git::default_branch(root)?;
        let unmerged = match &base {
            Some(base) if snapshot.head.is_some() && snapshot.branch.as_ref() != Some(base) => {
                ade_git::ahead_of(root, base).unwrap_or_default()
            }
            _ => 0,
        };
        let address = ade_git::origin_address(root);
        let (made, earlier) = match files.is_empty() {
            true => made(root, &snapshot, base.as_deref()),
            false => (Vec::new(), Vec::new()),
        };
        Ok(Self {
            snapshot,
            files,
            base,
            unmerged,
            remote: ade_git::has_origin(root).unwrap_or_default(),
            server: address.as_deref().and_then(|at| Server::at(at).name()),
            repo: address.as_deref().and_then(Repo::at),
            under_way: ade_git::under_way(root),
            merging: ade_git::merging(root).unwrap_or_default().map(Arc::new),
            made,
            earlier,
        })
    }

    pub fn branch_label(&self) -> String {
        self.snapshot
            .branch
            .clone()
            .or_else(|| self.snapshot.head.clone())
            .unwrap_or_else(|| DETACHED.to_owned())
    }

    pub(in crate::cockpit) fn as_listed(&self) -> Seen<'_> {
        Seen {
            files: &self.files,
            statuses: &self.snapshot.files,
        }
    }

    pub fn private_file(&self) -> Option<&str> {
        let mut files = self.files.iter();
        let found = files.find(|file| ade_git::is_a_secret(file))?;
        Some(found.path.as_str())
    }

    pub fn staged(&self) -> impl Iterator<Item = &FileStatus> {
        let statuses = self.snapshot.files.iter();
        statuses.filter(|file| file.staged.is_some())
    }

    pub fn has_a_commit(&self) -> bool {
        let mut files = self.files.iter();
        self.staged().next().is_some() || files.any(|file| !ade_git::is_a_secret(file))
    }

    pub fn is_on_a_copy_of_its_own(&self) -> bool {
        is_on_a_copy_of_its_own(&self.snapshot)
    }

    pub fn goes_to_github(&self) -> bool {
        self.server == Some(Kind::GitHub.name())
    }

    pub fn waits_to_be_sent(&self) -> bool {
        let is_whole = self.files.is_empty() && self.under_way.is_none();
        let has_its_branch = self.remote && self.base.is_some() && !self.on_base();
        let is_there = self.is_on_a_copy_of_its_own() && self.snapshot.ahead == 0;
        is_whole
            && has_its_branch
            && self.snapshot.branch.is_some()
            && self.unmerged > 0
            && !is_there
    }

    pub fn on_base(&self) -> bool {
        self.base.is_some() && self.snapshot.branch == self.base
    }

    pub fn stat(&self) -> DiffStat {
        let sum = |count: fn(&FileDiff) -> u32| {
            self.files
                .iter()
                .fold(0u32, |total, file| total.saturating_add(count(file)))
        };
        DiffStat {
            added: sum(|file| file.added),
            removed: sum(|file| file.removed),
            files: u32::try_from(self.files.len()).unwrap_or(u32::MAX),
        }
    }

    pub fn review(&self) -> Review {
        if self.snapshot.has_conflicts() {
            Review::Conflicts
        } else if !self.files.is_empty() {
            Review::Uncommitted
        } else if self.unmerged > 0 {
            Review::ReadyToMerge
        } else {
            Review::Clean
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::*;

    const MENU: &str = "menu.js";

    fn repository() -> tempfile::TempDir {
        ade_git::isolate();
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(MENU), "tea: 700\n").unwrap();
        for arguments in [
            vec!["init", "--quiet"],
            vec!["add", "--all"],
            vec!["commit", "--quiet", "--message=menu"],
        ] {
            let done = Command::new("git")
                .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
                .args(arguments)
                .current_dir(folder.path())
                .status();
            assert!(done.unwrap().success());
        }
        folder
    }

    #[test]
    fn a_look_while_git_writes_the_files_does_not_know_where_an_edit_went() {
        let folder = repository();
        fs::write(folder.path().join(MENU), "tea: 750\n").unwrap();
        let seen = GitView::read(folder.path()).unwrap();
        assert_eq!(seen.files.len(), 1, "the edit is in sight");
        assert!(seen.snapshot.elsewhere.head_went.is_some());

        let lock = folder.path().join(".git/index.lock");
        fs::write(&lock, "").unwrap();
        fs::write(folder.path().join(MENU), "tea: 700\n").unwrap();
        let unsteady = GitView::read(folder.path()).unwrap();
        assert!(unsteady.files.is_empty(), "the edit left the sight");
        let (now, before) = (&unsteady.snapshot.elsewhere, &seen.snapshot.elsewhere);
        assert!(!now.took_nothing_since(before), "git was not done yet");

        fs::remove_file(&lock).unwrap();
        let steady = GitView::read(folder.path()).unwrap();
        assert!(steady.snapshot.elsewhere.took_nothing_since(before));
    }
}
