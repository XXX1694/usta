use std::path::PathBuf;
use std::sync::Arc;

use ade_git::{Held, Met, Trial};

use super::Between;
use crate::cockpit::GitView;

pub(super) struct Seat {
    pub(super) root: PathBuf,
    pub(super) view: Arc<GitView>,
    pub(super) since: Option<String>,
}

impl Seat {
    fn held(&self) -> Option<Held> {
        let files = &self.view.snapshot.files;
        match Held::of(&self.root, files, self.since.as_deref()) {
            Ok(held) => held.filter(|held| !held.is_empty()),
            Err(error) => {
                tracing::debug!(kind = %error.in_short(), "what a copy holds was not read");
                None
            }
        }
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

    pub(super) fn looks(self, seats: Vec<Seat>) -> (Vec<Between>, Self) {
        let held: Vec<(PathBuf, Held)> = seats
            .into_iter()
            .filter_map(|seat| seat.held().map(|held| (seat.root, held)))
            .collect();
        let (mut found, mut book) = (Vec::new(), Self::default());
        for (at, (root, one)) in held.iter().enumerate() {
            for (beside, other) in &held[at + 1..] {
                let Some(trial) = Trial::of(one, other) else {
                    continue;
                };
                let Some(files) = self.tries(&trial) else {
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
