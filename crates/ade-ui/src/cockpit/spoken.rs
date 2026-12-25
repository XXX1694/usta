use ade_core::{EventId, SessionId, Spoken, Store};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;

#[derive(Debug, Default)]
pub struct Talked {
    pub found: Vec<Spoken>,
    pub is_whole: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpokenPlace {
    pub session: SessionId,
    pub event: EventId,
    pub at: DateTime<Utc>,
}

#[derive(Default)]
pub(super) struct Search {
    bound_for: Option<SpokenPlace>,
    way_back: Option<(SessionId, String)>,
}

fn found(store: &Store, ways: &[String], most: usize) -> Vec<Spoken> {
    for words in ways {
        match store.find_spoken(words, most) {
            Ok(found) if found.is_empty() => {}
            Ok(found) => return found,
            Err(error) => {
                tracing::warn!(%error, "the talks could not be searched");
                break;
            }
        }
    }
    Vec::new()
}

impl Cockpit {
    pub fn find_spoken(
        &self,
        ways: Vec<String>,
        most: usize,
        cx: &mut Context<Self>,
    ) -> Task<Talked> {
        let store = self.store.clone();
        cx.background_spawn(async move {
            match store {
                Some(store) => Talked {
                    found: found(&store, &ways, most),
                    is_whole: store.hears_everything().unwrap_or(true),
                },
                None => Talked {
                    found: Vec::new(),
                    is_whole: true,
                },
            }
        })
    }

    pub fn reach_place(&mut self, place: SpokenPlace, words: String, cx: &mut Context<Self>) {
        self.search = Search {
            bound_for: Some(place),
            way_back: Some((place.session, words)),
        };
        self.reach_session(place.session, cx);
        cx.notify();
    }

    pub(crate) fn bound_for(&self, session: SessionId) -> Option<SpokenPlace> {
        self.search
            .bound_for
            .filter(|place| place.session == session)
    }

    pub(crate) fn arrives(&mut self) {
        self.search.bound_for = None;
    }

    pub(crate) fn goes_elsewhere_than_found(&mut self, session: Option<SessionId>) {
        let is_there = |place: &SpokenPlace| Some(place.session) == session;
        self.search.bound_for = self.search.bound_for.filter(is_there);
    }

    pub(crate) fn take_the_way_back(&mut self) -> Option<String> {
        let (session, words) = self.search.way_back.take()?;
        (self.shown_session() == Some(session)).then_some(words)
    }
}
