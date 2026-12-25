use std::mem;
use std::sync::{Arc, Weak};
use std::time::Duration;

use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::sleep;

use crate::error::StoreError;
use crate::store::{Packing, Store};
use crate::time;

const AFTER_THE_START: Duration = Duration::from_secs(20);
const A_BREATH: Duration = Duration::from_millis(50);
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Tidies(JoinHandle<()>);

impl Tidies {
    pub fn over(store: &Arc<Store>) -> Self {
        Self::after(AFTER_THE_START, store)
    }

    fn after(pause: Duration, store: &Arc<Store>) -> Self {
        let store = Arc::downgrade(store);
        Self(tokio::spawn(async move {
            sleep(pause).await;
            while store.strong_count() > 0 {
                forget_old_copies(&store).await;
                match pack(&store).await {
                    Ok(Packing { events: 0, .. }) => {}
                    Ok(packing) => {
                        let (events, saved) = (packing.events, packing.saved());
                        tracing::info!(events, saved, "old details are packed");
                    }
                    Err(error) => tracing::warn!(%error, "old details are not packed"),
                }
                sleep(A_DAY).await;
            }
        }))
    }
}

impl Drop for Tidies {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn forget_old_copies(store: &Weak<Store>) {
    let Some(store) = store.upgrade() else {
        return;
    };
    if let Ok(Err(error)) = spawn_blocking(move || store.forget_old_copies()).await {
        tracing::warn!(%error, "old copies of the history stay");
    }
}

async fn pack(store: &Weak<Store>) -> Result<Packing, StoreError> {
    let mut packing = Packing::default();
    while let Some(store) = store.upgrade() {
        let mut taken = mem::take(&mut packing);
        let step = spawn_blocking(move || {
            let goes_on = store.pack_old_details(time::now(), &mut taken)?;
            if !goes_on && store.give_space_back()? {
                tracing::info!("the space of old details went back to the disk");
            }
            Ok::<_, StoreError>((goes_on, taken))
        });
        let Ok(step) = step.await else {
            break;
        };
        let (goes_on, taken) = step?;
        packing = taken;
        if !goes_on {
            break;
        }
        sleep(A_BREATH).await;
    }
    Ok(packing)
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;
    use crate::ids::SessionId;
    use crate::session::{Stage, TaskSession};
    use crate::trace::{TraceEvent, TraceKind, TracePayload};

    fn an_old_session(store: &Store, events: usize) -> SessionId {
        let mut session = TaskSession::new("Shop", "", "/work/shop");
        session.updated_at = time::now() - TimeDelta::days(45);
        store.upsert_session(&session).unwrap();
        for number in 0..events {
            let said = TracePayload::Command {
                command: "cargo test".to_owned(),
                exit_code: Some(0),
                output: format!("test {number} is fine\\n").repeat(200),
            };
            let ran = TraceEvent::new(session.id, Stage::Direct, "", TraceKind::Command, "Ran");
            store.upsert_trace_event(&ran.with_payload(said)).unwrap();
        }
        session.id
    }

    #[tokio::test]
    async fn an_old_history_is_packed_while_usta_runs() {
        let store = Arc::new(Store::open_in_memory().unwrap());
        let id = an_old_session(&store, 300);
        let before = store.trace_events(id).unwrap();
        let size = || store.size(time::now()).unwrap().old_details;
        let whole = size();
        let later = Tidies::over(&store);
        let tidies = Tidies::after(Duration::ZERO, &store);
        while size() * 4 > whole {
            sleep(A_BREATH).await;
        }
        assert!(store.trace_events(id).unwrap() == before);
        drop((later, tidies));
    }

    #[tokio::test]
    async fn space_a_quit_left_behind_is_given_back_after_the_next_start() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let store = Store::open(&file).unwrap();
        let id = an_old_session(&store, 2_500);
        let before = store.trace_events(id).unwrap();
        let mut packing = Packing::default();
        while store.pack_old_details(time::now(), &mut packing).unwrap() {}
        assert_eq!(packing.events, 2_500);
        drop(store);
        let whole = file.metadata().unwrap().len();

        let store = Arc::new(Store::open(&file).unwrap());
        assert_eq!(pack(&Arc::downgrade(&store)).await.unwrap().events, 0);

        let left = file.metadata().unwrap().len();
        assert!(left * 4 < whole, "{whole} {left}");
        assert!(store.trace_events(id).unwrap() == before);
    }

    #[tokio::test]
    async fn a_store_that_is_put_away_is_not_held() {
        let store = Arc::new(Store::open_in_memory().unwrap());
        an_old_session(&store, 300);
        let held = Arc::downgrade(&store);
        drop(store);
        assert_eq!(pack(&held).await.unwrap(), Packing::default());
    }
}
