use std::path::PathBuf;
use std::sync::Arc;

use ade_git::{GitError, Held, Met, Trial};

use super::Between;
use crate::cockpit::GitView;

pub(super) struct Seat {
    pub(super) root: PathBuf,
    pub(super) view: Arc<GitView>,
    pub(super) since: Option<String>,
}

impl Seat {
    fn held(&self) -> Result<Option<Held>, GitError> {
        let files = &self.view.snapshot.files;
        let held = Held::of(&self.root, files, self.since.as_deref())?;
        Ok(held.filter(|held| !held.is_empty()))
    }
}

#[derive(Default)]
struct Read {
    held: Vec<(PathBuf, Held)>,
    unread: Vec<PathBuf>,
}

impl Read {
    fn of(seats: Vec<Seat>) -> Self {
        let mut read = Self::default();
        for seat in seats {
            match seat.held() {
                Ok(held) => read.held.extend(held.map(|held| (seat.root, held))),
                Err(error) => {
                    tracing::debug!(kind = %error.in_short(), "what a copy holds was not read");
                    read.unread.push(seat.root);
                }
            }
        }
        read
    }

    fn leaves_open(&self, between: &Between) -> bool {
        let is_unread = |root: &PathBuf| self.unread.contains(root);
        let is_here = |root: &PathBuf| self.held.iter().any(|(known, _)| known == root);
        between.roots.iter().any(is_unread)
            && between.roots.iter().all(|it| is_unread(it) || is_here(it))
    }
}

#[derive(Default)]
pub(super) struct Book(Vec<(Trial, Vec<Met>)>);

impl Book {
    fn known(&self, trial: &Trial) -> Option<Vec<Met>> {
        let known = self.0.iter().find(|(known, _)| known == trial);
        known.map(|(_, met)| met.clone())
    }

    fn tries(&self, trial: &Trial) -> Option<Vec<Met>> {
        if let Some(met) = self.known(trial) {
            return Some(met);
        }
        let ran = trial.run();
        ran.inspect_err(|error| {
            tracing::debug!(kind = %error.in_short(), "two copies were not compared");
        })
        .ok()
    }

    pub(super) fn looks(self, seats: Vec<Seat>, before: &[Between]) -> (Vec<Between>, Self) {
        let read = Read::of(seats);
        let is_open = |between: &&Between| read.leaves_open(between);
        let mut found: Vec<Between> = before.iter().filter(is_open).cloned().collect();
        let mut book = Self::default();
        for (at, (root, one)) in read.held.iter().enumerate() {
            for (beside, other) in &read.held[at + 1..] {
                let Some(trial) = Trial::of(one, other) else {
                    continue;
                };
                let Some(files) = self.tries(&trial) else {
                    let of_these = |known: &&Between| known.roots == [root.clone(), beside.clone()];
                    found.extend(before.iter().find(of_these).cloned());
                    continue;
                };
                if !files.is_empty() {
                    found.push(Between {
                        roots: [root.clone(), beside.clone()],
                        files: files.as_slice().into(),
                    });
                }
                book.0.push((trial, files));
            }
        }
        (found, book)
    }
}

#[cfg(test)]
mod tests {
    use ade_git::Snapshot;

    use super::*;

    fn seat(root: &str) -> Seat {
        let snapshot = Snapshot {
            root: root.into(),
            branch: None,
            head: None,
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: None,
            ahead: 0,
            behind: 0,
            files: Vec::new(),
        };
        let view = GitView {
            snapshot,
            files: Vec::new(),
            base: None,
            unmerged: 0,
            is_counted: true,
            remote: false,
            server: None,
            repo: None,
            under_way: None,
            merging: None,
            made: Vec::new(),
            earlier: Vec::new(),
        };
        Seat {
            root: root.into(),
            view: Arc::new(view),
            since: None,
        }
    }

    #[test]
    fn a_copy_that_was_not_read_keeps_what_was_known_of_it() {
        let folder = tempfile::tempdir().unwrap();
        let roots = ["pay", "profile"].map(|name| folder.path().join(name));
        let known = Between {
            roots: roots.clone(),
            files: [Met {
                path: "lib/theme.dart".to_owned(),
                places: 1,
            }]
            .into(),
        };
        let seats = || roots.iter().map(|root| seat(root.to_str().unwrap()));
        let before = [known.clone()];
        let (found, _) = Book::default().looks(seats().collect(), &before);
        assert_eq!(found, [known], "neither folder can be read");
        let (found, _) = Book::default().looks(seats().take(1).collect(), &before);
        assert_eq!(found, [], "one of them was left");
    }
}
