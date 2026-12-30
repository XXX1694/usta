use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ade_core::SessionId;

use super::errand::Errand;

const GOOD_FOR: Duration = Duration::from_secs(30 * 60);
const UNASKED: &str = "The person was not asked about this, so nothing was done on the phone. \
                       Each of these steps needs their yes in Usta. Call it from the session \
                       itself, or ask the person to do it by hand.";
const ANOTHER: &str = "This is not what the person was shown, so nothing was done on the phone. \
                       Call it again, so that they see what it does now.";

type Key = (SessionId, String);

#[derive(Default)]
pub(crate) struct Agreed {
    shown: Mutex<HashMap<Key, (Instant, Option<Errand>)>>,
}

impl Agreed {
    fn shown(&self) -> MutexGuard<'_, HashMap<Key, (Instant, Option<Errand>)>> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn is_shown(&self, session: SessionId, tool: &str, errand: Option<Errand>) {
        let key = (session, tool.to_owned());
        self.shown().insert(key, (Instant::now(), errand));
    }

    pub(super) fn lets(
        &self,
        session: SessionId,
        tool: &str,
        errand: &Errand,
    ) -> Result<(), String> {
        let shown = self.shown().remove(&(session, tool.to_owned()));
        match shown.filter(|(at, _)| at.elapsed() < GOOD_FOR) {
            Some((_, Some(shown))) if shown.is_the_same_as(errand) => Ok(()),
            Some(_) => Err(ANOTHER.to_owned()),
            None => Err(UNASKED.to_owned()),
        }
    }

    pub(crate) fn forget(&self, session: SessionId) {
        self.shown().retain(|(of, _), _| *of != session);
    }
}
