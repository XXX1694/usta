use std::cell::OnceCell;
use std::sync::Arc;

use chrono::{DateTime, Utc};

use super::happened::{self, Happened, Happening};
use crate::ids::{EventId, SessionId};
use crate::proof::{Proof, Stood};

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: EventId,
    pub at: DateTime<Utc>,
    pub words: String,
    pub is_undone: bool,
    pub steps: usize,
    session: SessionId,
    done: Vec<Happening>,
    proofs: Vec<Arc<Proof>>,
    has_a_commit: bool,
    stood: OnceCell<Stood>,
}

fn is_a_commit(happening: &Happening) -> bool {
    matches!(happening.what, Happened::Committed(_))
}

impl Request {
    pub(super) fn new(
        session: SessionId,
        id: EventId,
        at: DateTime<Utc>,
        words: String,
        done: Vec<Happening>,
    ) -> Self {
        Self {
            id,
            at,
            words,
            is_undone: false,
            steps: 0,
            session,
            has_a_commit: done.iter().any(is_a_commit),
            done,
            proofs: Vec::new(),
            stood: OnceCell::new(),
        }
    }

    pub(super) fn apart(self) -> (Happening, Vec<Happening>, Vec<Arc<Proof>>) {
        let asked = Happening {
            id: self.id,
            at: self.at,
            until: self.at,
            what: Happened::Asked(self.words),
        };
        (asked, self.done, self.proofs)
    }

    pub(super) fn learns(&mut self, happening: Happening) -> bool {
        self.has_a_commit |= is_a_commit(&happening);
        let is_news = happened::keep(&mut self.done, happening);
        if is_news {
            self.stood = OnceCell::new();
        }
        is_news
    }

    pub(super) fn proves(&mut self, proof: &Arc<Proof>) -> bool {
        let place = self
            .proofs
            .partition_point(|known| known.began_at < proof.began_at);
        match self.proofs.get_mut(place) {
            Some(known) if known.began_at == proof.began_at => {
                if Arc::ptr_eq(known, proof) || known == proof {
                    return false;
                }
                *known = Arc::clone(proof);
            }
            _ => self.proofs.insert(place, Arc::clone(proof)),
        }
        self.stood = OnceCell::new();
        true
    }

    pub(super) fn gives_what_came_after(&mut self, at: DateTime<Utc>) -> Vec<Happening> {
        let place = self.proofs.partition_point(|proof| proof.began_at < at);
        self.proofs.truncate(place);
        self.stood = OnceCell::new();
        let after = happened::split_at(&mut self.done, at);
        self.has_a_commit = self.done.iter().any(is_a_commit);
        after
    }

    fn proof(&self) -> Proof {
        let kept = self.proofs.iter().map(|proof| Proof::clone(proof));
        Proof::joined(kept).unwrap_or_else(|| {
            Proof::of_a_request(self.session, (&self.words, self.at), &self.done)
        })
    }

    pub fn stood(&self) -> Stood {
        *self.stood.get_or_init(|| self.proof().stood())
    }

    pub fn said(&self) -> Option<String> {
        self.proof().said_of_a_request()
    }

    pub fn is_proven(&self) -> bool {
        !self.proofs.is_empty()
    }

    pub fn change(&self) -> (usize, u32, u32) {
        let proof = self.proof();
        let changes = proof.changes.iter();
        changes.fold((0, 0, 0), |(files, added, removed), change| {
            (
                files + 1,
                added.saturating_add(change.added),
                removed.saturating_add(change.removed),
            )
        })
    }

    pub fn has_a_commit(&self) -> bool {
        self.has_a_commit
    }

    pub fn commit(&self) -> Option<Option<&str>> {
        self.done.iter().rev().find_map(|it| match &it.what {
            Happened::Committed(subject) => Some(subject.as_deref()),
            _ => None,
        })
    }
}
