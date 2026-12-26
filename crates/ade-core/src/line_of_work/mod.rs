mod happened;
mod request;
mod undone;

use std::sync::Arc;

use chrono::{DateTime, Utc};

pub(crate) use happened::{Happened, Happening, edited};
pub use request::Request;

use crate::ids::{EventId, SessionId};
use crate::proof::Proof;
use crate::trace::TraceEvent;
use undone::Return;

pub const GO_ON: &str = "continue";
pub const MOST_REQUESTS: usize = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineOfWork {
    requests: Vec<Request>,
    returns: Vec<Return>,
    loose: Vec<Happening>,
    revision: u64,
}

impl LineOfWork {
    pub fn requests(&self) -> &[Request] {
        &self.requests
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn place_of(&self, request: EventId) -> Option<usize> {
        self.requests.iter().position(|known| known.id == request)
    }

    pub fn place_at(&self, at: DateTime<Utc>) -> Option<usize> {
        self.requests
            .partition_point(|known| known.at <= at)
            .checked_sub(1)
    }

    pub fn near(&self, at: DateTime<Utc>) -> Option<usize> {
        let apart = |known: &Request| (known.at - at).abs();
        let nearest = self.requests.iter().enumerate();
        let nearest = nearest.min_by_key(|(_, known)| apart(known));
        let near = nearest.filter(|(_, known)| apart(known) <= undone::BELONGS_WITHIN);
        near.map(|(place, _)| place)
    }

    pub fn hears(&mut self, event: &TraceEvent) -> bool {
        let last = self.requests.last_mut();
        if let Some(last) = last.filter(|_| event.finished_at.is_some()) {
            last.steps += 1;
        }
        match Happening::of(event) {
            Some(happening) => self.learns(event.session_id, happening),
            None => false,
        }
    }

    pub fn joins(&mut self, session: SessionId, earlier: Self) {
        let Self {
            requests,
            returns,
            loose,
            ..
        } = earlier;
        for request in requests {
            let (asked, done, proofs) = request.apart();
            self.learns(session, asked);
            done.into_iter().for_each(|it| {
                self.learns(session, it);
            });
            proofs.into_iter().for_each(|proof| {
                self.proves(&proof);
            });
        }
        for back in returns {
            self.goes_back(back);
        }
        for happening in loose {
            self.learns(session, happening);
        }
    }

    pub(crate) fn begins_to_count(&mut self) {
        for request in &mut self.requests {
            request.steps = 0;
        }
    }

    pub fn proves(&mut self, proof: &Arc<Proof>) -> bool {
        let Some(place) = self.place_at(proof.began_at) else {
            return false;
        };
        let is_news = self.requests[place].proves(proof);
        self.revision += u64::from(is_news);
        is_news
    }

    pub fn keeps_a_commit(
        &mut self,
        session: SessionId,
        hash: &str,
        (at, subject): (DateTime<Utc>, String),
    ) -> bool {
        let happening = Happening {
            id: EventId::derived(session, hash),
            at,
            until: at,
            what: Happened::Committed(Some(subject)),
        };
        self.learns(session, happening)
    }

    pub(crate) fn learns(&mut self, session: SessionId, happening: Happening) -> bool {
        let is_news = match happening.what {
            Happened::Asked(_) => self.asked(session, happening),
            Happened::WentBack { to, before } => self.goes_back(Return {
                id: happening.id,
                at: happening.at,
                to,
                before,
            }),
            _ => match self.place_at(happening.at) {
                Some(place) => self.requests[place].learns(happening),
                None => {
                    happened::keep(&mut self.loose, happening);
                    false
                }
            },
        };
        self.revision += u64::from(is_news);
        is_news
    }

    fn asked(&mut self, session: SessionId, happening: Happening) -> bool {
        let Happened::Asked(words) = &happening.what else {
            return false;
        };
        if let Some(known) = self.requests.iter_mut().find(|it| it.id == happening.id) {
            let is_said_anew = known.words != *words;
            known.words.clone_from(words);
            return is_said_anew;
        }
        let at = happening.at;
        let place = self.requests.partition_point(|known| known.at <= at);
        let after = match place.checked_sub(1) {
            Some(before) => self.requests[before].gives_what_came_after(at),
            None => happened::split_at(&mut self.loose, at),
        };
        let request = Request::new(session, happening.id, at, words.clone(), after);
        self.requests.insert(place, request);
        if self.requests.len() > MOST_REQUESTS {
            self.requests.remove(0);
        }
        self.finds_what_was_undone();
        true
    }

    fn goes_back(&mut self, back: Return) -> bool {
        if self.returns.iter().any(|known| known.id == back.id) {
            return false;
        }
        let place = self.returns.partition_point(|known| known.at <= back.at);
        self.returns.insert(place, back);
        self.finds_what_was_undone();
        self.revision += 1;
        true
    }

    fn finds_what_was_undone(&mut self) {
        let asked: Vec<DateTime<Utc>> = self.requests.iter().map(|it| it.at).collect();
        let undone = undone::undone(&asked, &self.returns);
        for (request, is_undone) in self.requests.iter_mut().zip(undone) {
            request.is_undone = is_undone;
        }
    }
}
