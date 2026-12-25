use std::path::PathBuf;
use std::sync::Arc;

use ade_git::{Commit, CommitId, Log, Name, NameKind, Telling};
#[cfg(test)]
use ade_git::{History, View};

pub(crate) struct Sample {
    telling: Telling,
    author: Arc<str>,
}

impl Sample {
    pub(crate) fn by(author: &str) -> Self {
        Self {
            telling: Telling::default(),
            author: author.into(),
        }
    }

    pub(crate) fn commit(&mut self, subject: &str, seconds: i64, parents: &[CommitId]) -> CommitId {
        let number = u32::try_from(self.telling.commits.len() + 1).unwrap_or(u32::MAX);
        let id = CommitId::numbered(number);
        self.commit_called(id, subject, seconds, parents);
        id
    }

    pub(crate) fn commit_called(
        &mut self,
        id: CommitId,
        subject: &str,
        seconds: i64,
        parents: &[CommitId],
    ) {
        self.telling.commits.push(Commit {
            id,
            parents: parents.into(),
            subject: subject.into(),
            author: Arc::clone(&self.author),
            seconds,
        });
    }

    pub(crate) fn written_by(&mut self, author: &str) {
        self.author = author.into();
    }

    pub(crate) fn name(&mut self, kind: NameKind, text: &str, at: CommitId) {
        self.telling.names.push(Name {
            kind,
            text: text.to_owned(),
            at,
            folder: None,
            here: false,
            copy: None,
        });
    }

    pub(crate) fn worktree(&mut self, text: &str, at: CommitId, folder: impl Into<PathBuf>) {
        self.name(NameKind::Branch, text, at);
        if let Some(name) = self.telling.names.last_mut() {
            name.folder = Some(folder.into());
        }
    }

    pub(crate) fn here(&mut self, text: &str, at: CommitId, folder: impl Into<PathBuf>) {
        self.worktree(text, at, folder);
        if let Some(name) = self.telling.names.last_mut() {
            name.here = true;
        }
    }

    pub(crate) fn on_the_server(&mut self, branch: &str, at: CommitId) {
        let copy = format!("origin/{branch}");
        self.name(NameKind::Server, &copy, at);
        let mut names = self.telling.names.iter_mut();
        if let Some(name) = names.find(|name| name.text == branch) {
            name.copy = Some(copy);
        }
    }

    pub(crate) fn log(self) -> Log {
        Log::told(self.telling)
    }
}

#[cfg(test)]
pub(crate) fn line(told: &[(&str, i64)]) -> Log {
    let mut sample = Sample::by("Usta");
    let mut parents = Vec::new();
    for (subject, seconds) in told {
        parents = vec![sample.commit(subject, *seconds, &parents)];
    }
    if let Some(tip) = parents.first() {
        sample.here("main", *tip, "/work/app");
    }
    sample.log()
}

#[cfg(test)]
pub(crate) fn told(commits: &[(&str, i64)]) -> History {
    line(commits).seen(&View::of_every_branch(), None)
}
