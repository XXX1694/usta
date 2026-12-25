use std::mem;
use std::sync::{Arc, Weak};
use std::time::Duration;

use tokio::sync::Notify;
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::sleep;

use crate::error::StoreError;
use crate::store::{Hearing, Store};

const AFTER_THE_START: Duration = Duration::from_secs(5);
const A_BREATH: Duration = Duration::from_millis(50);
const AFTER_A_FAILURE: Duration = Duration::from_secs(60 * 60);
const AT_ONCE: usize = 100;
const PAGES_AT_ONCE: u16 = 64;

pub struct Listens(JoinHandle<()>);

impl Listens {
    pub fn to(store: &Arc<Store>) -> Self {
        Self::after(AFTER_THE_START, store)
    }

    fn after(pause: Duration, store: &Arc<Store>) -> Self {
        let deletions = store.deletions();
        let store = Arc::downgrade(store);
        Self(tokio::spawn(async move {
            sleep(pause).await;
            tokio::join!(hears_the_older(&store), forgets(&store, &deletions));
        }))
    }
}

async fn hears_the_older(store: &Weak<Store>) {
    while store.strong_count() > 0 {
        match hear(store).await {
            Ok(0) => return,
            Ok(events) => {
                tracing::info!(events, "older talks can be searched");
                return;
            }
            Err(error) => tracing::warn!(%error, "older talks are not read"),
        }
        sleep(AFTER_A_FAILURE).await;
    }
}

async fn forgets(store: &Weak<Store>, deletions: &Notify) {
    while store.strong_count() > 0 {
        if let Err(error) = forget(store).await {
            tracing::warn!(%error, "the words of deleted talks are still in the index");
        }
        deletions.notified().await;
    }
}

async fn forget(store: &Weak<Store>) -> Result<(), StoreError> {
    while let Some(store) = store.upgrade() {
        let step = spawn_blocking(move || store.forget_the_deleted(PAGES_AT_ONCE));
        let Ok(goes_on) = step.await else {
            break;
        };
        if !goes_on? {
            break;
        }
        sleep(A_BREATH).await;
    }
    Ok(())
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

    fn talk(store: &Store, word: &str) -> TaskSession {
        let session = TaskSession::new("Shop", "", "/work/shop");
        store.upsert_session(&session).unwrap();
        let text = format!("The {word} is painted");
        let said = TraceEvent::new(session.id, Stage::Direct, "", TraceKind::Prompt, "Boat")
            .with_payload(TracePayload::Text { text });
        store.upsert_trace_event(&said).unwrap();
        session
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
    async fn the_words_of_a_deleted_talk_leave_the_file_while_usta_runs() {
        let store = Arc::new(Store::open_in_memory().unwrap());
        let talks: Vec<TaskSession> = ["lighthouse", "harbour"]
            .map(|word| talk(&store, word))
            .into();
        let listens = Listens::after(Duration::ZERO, &store);
        store.delete_session(talks[0].id).unwrap();
        while store.holds_words_of_the_deleted().unwrap() {
            sleep(A_BREATH).await;
        }
        assert!(store.find_spoken("lighthouse", 5).unwrap().is_empty());
        assert_eq!(store.find_spoken("harbour", 5).unwrap().len(), 1);
        drop(listens);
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
