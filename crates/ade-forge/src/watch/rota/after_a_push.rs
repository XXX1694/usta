use ade_core::ids::SessionId;
use chrono::{DateTime, Utc};

use super::{News, Rota, in_seconds};

const AFTER_A_PUSH: [i64; 2] = [5, 30];

impl Rota {
    pub fn pushed(&mut self, session: SessionId, now: DateTime<Utc>) {
        let Some(looked) = self.sessions.get_mut(&session) else {
            return;
        };
        looked.place.is_pushed = true;
        let watched = looked.pr.as_ref().and_then(|id| self.prs.get_mut(id));
        match watched.filter(|watched| !watched.is_over()) {
            Some(watched) => watched.soon = in_seconds(now, &AFTER_A_PUSH),
            None => looked.seeks = in_seconds(now, &AFTER_A_PUSH),
        }
    }

    pub fn waits_for_new_checks(
        &mut self,
        session: SessionId,
        head: &str,
        now: DateTime<Utc>,
    ) -> Vec<News> {
        let looked = self.sessions.get(&session);
        let Some(id) = looked.and_then(|looked| looked.pr.clone()) else {
            return Vec::new();
        };
        let watched = self.prs.get_mut(&id);
        match watched.is_some_and(|watched| watched.waits_for_new_checks(head, now)) {
            true => self.news_of(&id, |_| true),
            false => Vec::new(),
        }
    }
}
