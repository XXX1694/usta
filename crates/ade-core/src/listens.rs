use std::mem;
use std::sync::{Arc, Weak};
use std::time::Duration;

use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::sleep;

use crate::error::StoreError;
use crate::store::{Hearing, Store};

const AFTER_THE_START: Duration = Duration::from_secs(5);
const A_BREATH: Duration = Duration::from_millis(50);
const AFTER_A_FAILURE: Duration = Duration::from_secs(60 * 60);
const AT_ONCE: usize = 100;

pub struct Listens(JoinHandle<()>);

impl Listens {
    pub fn to(store: &Arc<Store>) -> Self {
        Self::after(AFTER_THE_START, store)
    }

    fn after(pause: Duration, store: &Arc<Store>) -> Self {
        let store = Arc::downgrade(store);
        Self(tokio::spawn(async move {
            sleep(pause).await;
            while store.strong_count() > 0 {
                match hear(&store).await {
                    Ok(0) => return,
                    Ok(events) => {
                        tracing::info!(events, "older talks can be searched");
                        return;
                    }
                    Err(error) => tracing::warn!(%error, "older talks are not read"),
                }
                sleep(AFTER_A_FAILURE).await;
            }
        }))
    }
}

impl Drop for Listens {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn hear(store: &Weak<Store>) -> Result<u64, StoreError> {
    let mut hearing = Hearing::default();
    while let Some(store) = store.upgrade() {
        let mut heard = mem::take(&mut hearing);
        let page = spawn_blocking(move || {
            let goes_on = store.hear_older(&mut heard, AT_ONCE)?;
            Ok::<_, StoreError>((goes_on, heard))
        });
        let Ok(page) = page.await else {
            break;
        };
        let (goes_on, heard) = page?;
        hearing = heard;
        if !goes_on {
            break;
        }
        sleep(A_BREATH).await;
    }
    Ok(hearing.events)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::*;
    use crate::session::{Stage, TaskSession};
    use crate::trace::{TraceEvent, TraceKind, TracePayload};

    fn a_talk_before_the_index(file: &Path, events: usize) {
        let store = Store::open(file).unwrap();
        let session = TaskSession::new("Shop", "", "/work/shop");
        store.upsert_session(&session).unwrap();
        for number in 0..events {
            let text = format!("Boat {number} is painted");
            let said = TraceEvent::new(session.id, Stage::Direct, "", TraceKind::Prompt, "Boat")
                .with_payload(TracePayload::Text { text });
            store.upsert_trace_event(&said).unwrap();
        }
        drop(store);
        let mut sqlite = Command::new("/usr/bin/sqlite3");
        let forgets = sqlite.arg(file).arg("UPDATE sessions SET heard = 0;");
        assert!(forgets.status().unwrap().success());
    }

    #[tokio::test]
    async fn older_talks_are_read_while_usta_runs() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        a_talk_before_the_index(&file, 250);
        let store = Arc::new(Store::open(&file).unwrap());
        assert!(!store.hears_everything().unwrap());
        let listens = Listens::after(Duration::ZERO, &store);
        while !store.hears_everything().unwrap() {
            sleep(A_BREATH).await;
        }
        assert_eq!(store.find_spoken("249", 5).unwrap().len(), 1);
        drop(listens);
    }

    #[tokio::test]
    async fn every_event_is_read_once_and_a_quit_does_not_wait_for_it() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        a_talk_before_the_index(&file, 250);
        let store = Arc::new(Store::open(&file).unwrap());
        assert_eq!(hear(&Arc::downgrade(&store)).await.unwrap(), 250);

        a_talk_before_the_index(&file, 250);
        store.tidies_no_more();
        assert_eq!(hear(&Arc::downgrade(&store)).await.unwrap(), 0);
        assert!(!store.hears_everything().unwrap());
    }

    #[tokio::test]
    async fn a_store_that_is_put_away_is_not_held() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        a_talk_before_the_index(&file, 3);
        let store = Arc::new(Store::open(&file).unwrap());
        let held = Arc::downgrade(&store);
        drop(store);
        assert_eq!(hear(&held).await.unwrap(), 0);
    }
}
