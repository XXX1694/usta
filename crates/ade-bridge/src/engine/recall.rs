use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use ade_core::{Joined, SessionId, Store, StoreError};
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::timeout;

use super::Live;
use super::crew::MOST_KNOWN;

const WAITS_FOR_THE_STORE: Duration = Duration::from_secs(2);

type Asked = JoinHandle<Option<Vec<Joined>>>;
type Read = Arc<dyn Fn(SessionId) -> Result<Vec<Joined>, StoreError> + Send + Sync>;

#[derive(Clone, Default)]
pub struct Recalls(Arc<RwLock<Option<Read>>>);

impl Recalls {
    pub fn reads(&self, store: Arc<Store>) {
        self.reads_through(Arc::new(move |session| store.joined(session)));
    }

    fn reads_through(&self, read: Read) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = Some(read);
    }

    fn asks(&self, session: SessionId) -> Option<Asked> {
        let read = self
            .0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()?;
        Some(spawn_blocking(move || match read(session) {
            Ok(joined) => Some(joined),
            Err(error) => {
                tracing::warn!(%error, %session, "who worked here before cannot be read");
                None
            }
        }))
    }
}

#[derive(Debug, Default)]
pub(super) enum Recall {
    #[default]
    Owed,
    Asked(Asked),
    Done,
}

impl Live {
    pub(super) async fn recalls_its_crew(&mut self, memory: &Recalls) {
        let asked = match std::mem::take(&mut self.recall) {
            Recall::Done => {
                self.recall = Recall::Done;
                return;
            }
            Recall::Asked(asked) if !asked.is_finished() => {
                self.recall = Recall::Asked(asked);
                return;
            }
            Recall::Asked(asked) => Some(asked),
            Recall::Owed => memory.asks(self.session.id),
        };
        let Some(mut asked) = asked else {
            return;
        };
        match timeout(WAITS_FOR_THE_STORE, &mut asked).await {
            Ok(Ok(Some(joined))) => {
                self.crew_is_back(&joined);
                self.recall = Recall::Done;
            }
            Ok(_) => {}
            Err(_) => self.recall = Recall::Asked(asked),
        }
    }

    fn crew_is_back(&mut self, joined: &[Joined]) {
        let latest = joined.len().saturating_sub(MOST_KNOWN);
        for one in &joined[latest..] {
            if self.crew.came_back(&one.agent, one.launch, &one.kind) {
                self.roster.came_back(&one.agent, one.name.as_deref());
            }
        }
    }
}

#[cfg(test)]
mod tests;
