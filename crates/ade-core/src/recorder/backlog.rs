use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use super::weight::weight;
use crate::bus::BusEvent;
use crate::error::{StoreError, StoreTrouble};
use crate::store::Store;

const MAX_BATCH: usize = 256;
const MAX_BACKLOG: usize = 16_384;
const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_REFUSALS: u32 = 5;
const FIRST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(5);

struct Held {
    event: BusEvent,
    bytes: usize,
}

#[derive(Default)]
pub(super) struct Backlog {
    events: VecDeque<Held>,
    bytes: usize,
    one_by_one: usize,
    refusals: u32,
    outage: Option<Outage>,
    overflowed: u64,
    tells: Option<watch::Sender<Option<StoreTrouble>>>,
}

#[derive(Clone, Copy)]
struct Outage {
    retry_at: Instant,
    pause: Duration,
}

impl Backlog {
    pub(super) fn telling(tells: watch::Sender<Option<StoreTrouble>>) -> Self {
        Self {
            tells: Some(tells),
            ..Self::default()
        }
    }

    fn tell(&self, trouble: Option<StoreTrouble>) {
        if let Some(tells) = &self.tells {
            tells.send_if_modified(|told| {
                let is_news = *told != trouble;
                *told = trouble;
                is_news
            });
        }
    }

    pub(super) fn push(&mut self, event: BusEvent) {
        let bytes = weight(&event);
        self.hold(Held { event, bytes });
    }

    pub(super) fn append(&mut self, later: Self) {
        for held in later.events {
            self.hold(held);
        }
    }

    fn hold(&mut self, held: Held) {
        while self.events.len() >= MAX_BACKLOG
            || (!self.is_empty() && self.bytes + held.bytes > MAX_BYTES)
        {
            if self.overflowed == 0 {
                tracing::error!("too many events are waiting to be stored: dropping the oldest");
            }
            self.overflowed += 1;
            self.forget_front();
        }
        self.bytes += held.bytes;
        self.events.push_back(held);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub(super) fn len(&self) -> usize {
        self.events.len()
    }

    pub(super) fn due_at(&self) -> Option<Instant> {
        match self.outage {
            Some(outage) => Some(outage.retry_at),
            None => (!self.is_empty()).then(Instant::now),
        }
    }

    pub(super) async fn write(&mut self, store: &Arc<Store>) {
        while !self.events.is_empty() {
            let count = if self.one_by_one > 0 {
                1
            } else {
                self.events.len().min(MAX_BATCH)
            };
            let batch: Vec<BusEvent> = self
                .events
                .iter()
                .take(count)
                .map(|held| held.event.clone())
                .collect();
            let store = Arc::clone(store);
            let outcome = tokio::task::spawn_blocking(move || store.record(&batch)).await;
            match outcome {
                Ok(Ok(())) => self.stored(count),
                Ok(Err(error)) if error.is_about_the_data() && count > 1 => {
                    self.one_by_one = count;
                }
                Ok(Err(error)) => {
                    if !self.refused(&error) {
                        return;
                    }
                }
                Err(error) => {
                    tracing::error!(%error, "recorder write task failed");
                    self.pause();
                    return;
                }
            }
        }
    }

    fn stored(&mut self, count: usize) {
        self.bytes -= self
            .events
            .drain(..count)
            .map(|held| held.bytes)
            .sum::<usize>();
        self.one_by_one = self.one_by_one.saturating_sub(count);
        self.refusals = 0;
        if self.outage.take().is_some() {
            self.tell(None);
            tracing::info!("events are being stored again");
        }
    }

    fn refused(&mut self, error: &StoreError) -> bool {
        if error.is_about_the_data() {
            self.refusals += 1;
            if self.refusals >= MAX_REFUSALS {
                tracing::error!(%error, "dropping an event the store keeps refusing");
                self.forget_front();
                return true;
            }
        }
        if self.outage.is_none() {
            tracing::error!(%error, "events are not being stored, retrying");
        }
        if !error.is_about_the_data() {
            self.tell(Some(error.trouble()));
        }
        self.pause();
        false
    }

    fn pause(&mut self) {
        let pause = self
            .outage
            .map_or(FIRST_PAUSE, |outage| (outage.pause * 2).min(LONGEST_PAUSE));
        self.outage = Some(Outage {
            retry_at: Instant::now() + pause,
            pause,
        });
    }

    fn forget_front(&mut self) {
        if let Some(gone) = self.events.pop_front() {
            self.bytes -= gone.bytes;
        }
        self.one_by_one = self.one_by_one.saturating_sub(1);
        self.refusals = 0;
        if self.events.is_empty() {
            self.outage = None;
            self.tell(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::ProjectId;
    use crate::session::TaskSession;

    #[test]
    fn a_backlog_that_cannot_be_written_stays_bounded_and_keeps_the_newest() {
        let mut backlog = Backlog::default();
        let ids: Vec<ProjectId> = (0..MAX_BACKLOG + 3).map(|_| ProjectId::new()).collect();
        for id in &ids {
            backlog.push(BusEvent::ProjectRemoved(*id));
        }

        assert_eq!(backlog.len(), MAX_BACKLOG);
        assert!(matches!(
            backlog.events.front().map(|held| &held.event),
            Some(BusEvent::ProjectRemoved(id)) if *id == ids[3]
        ));
    }

    #[tokio::test]
    async fn nothing_is_left_to_retry_after_the_last_event_was_given_up() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("usta.db");
        let store = Arc::new(Store::open(&path).unwrap());
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TRIGGER refused BEFORE INSERT ON sessions
                 BEGIN SELECT RAISE(ABORT, 'no'); END;",
            )
            .unwrap();
        let mut backlog = Backlog::default();
        backlog.push(BusEvent::Session(Arc::new(TaskSession::new(
            "s", "", "/work",
        ))));
        for _ in 1..MAX_REFUSALS {
            backlog.write(&store).await;
            assert!(backlog.due_at().is_some());
        }
        backlog.write(&store).await;
        assert!(backlog.is_empty());
        assert_eq!(backlog.due_at(), None);
    }
}
