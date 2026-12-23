use std::path::PathBuf;
use std::sync::Arc;

use ade_git::{Commit, CommitId, History, Name, NameKind, Telling};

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

    pub(crate) fn commit(
        &mut self,
        subject: &str,
        seconds: i64,
        parents: &[CommitId],
    ) -> CommitId {
        let number = u32::try_from(self.telling.commits.len() + 1).unwrap_or(u32::MAX);
        let id = CommitId::numbered(number);
        self.telling.commits.push(Commit {
            id,
            parents: parents.into(),
            subject: subject.into(),
            author: Arc::clone(&self.author),
            seconds,
        });
        id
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
        });
    }

    pub(crate) fn worktree(&mut self, text: &str, at: CommitId, folder: impl Into<PathBuf>) {
        self.name(NameKind::Branch, text, at);
        if let Some(name) = self.telling.names.last_mut() {
            name.folder = Some(folder.into());
        }
    }

    pub(crate) fn here(&mut self, branch: &str, at: CommitId, upstream: Option<CommitId>) {
        self.name(NameKind::Branch, branch, at);
        if let Some(name) = self.telling.names.last_mut() {
            name.here = true;
        }
        self.telling.head = Some(at);
        self.telling.branch = Some(branch.to_owned());
        self.telling.upstream = upstream;
    }

    pub(crate) fn told(&self, before: Option<&History>) -> History {
        History::told(self.telling.clone(), before)
    }
}

#[cfg(test)]
pub(crate) fn told(line: &[(&str, i64)]) -> History {
    let mut sample = Sample::by("Usta");
    let mut parents = Vec::new();
    for (subject, seconds) in line {
        parents = vec![sample.commit(subject, *seconds, &parents)];
    }
    if let Some(tip) = parents.first() {
        sample.here("main", *tip, None);
    }
    sample.told(None)
}
