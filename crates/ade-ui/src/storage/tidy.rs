use std::mem;
use std::sync::{Arc, Weak};
use std::time::Duration;

use ade_core::{Packing, Store, time};
use anyhow::Result;
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::sleep;

const AFTER_THE_START: Duration = Duration::from_secs(20);
const A_BREATH: Duration = Duration::from_millis(50);
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub(super) struct Tidies(JoinHandle<()>);

impl Tidies {
    pub(super) fn over(store: &Arc<Store>) -> Self {
        Self::after(AFTER_THE_START, store)
    }

    fn after(pause: Duration, store: &Arc<Store>) -> Self {
        let store = Arc::downgrade(store);
        Self(tokio::spawn(async move {
            sleep(pause).await;
            while store.strong_count() > 0 {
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

async fn pack(store: &Weak<Store>) -> Result<Packing> {
    let mut packing = Packing::default();
    while let Some(store) = store.upgrade() {
        let mut taken = mem::take(&mut packing);
        let step = spawn_blocking(move || {
            let goes_on = store.pack_old_details(time::now(), &mut taken)?;
            if !goes_on && taken.events > 0 {
                store.give_space_back(&taken)?;
            }
            Ok::<_, ade_core::StoreError>((goes_on, taken))
        });
        let (goes_on, taken) = step.await??;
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
    use ade_core::{SessionId, Stage, TaskSession, TraceEvent, TraceKind, TracePayload};
    use chrono::TimeDelta;

    use super::*;

    fn an_old_session(store: &Store) -> SessionId {
        let mut session = TaskSession::new("Shop", "", "/work/shop");
        session.updated_at = time::now() - TimeDelta::days(45);
        store.upsert_session(&session).unwrap();
        for number in 0..300 {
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
        let id = an_old_session(&store);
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
    async fn a_store_that_is_put_away_is_not_held() {
        let store = Arc::new(Store::open_in_memory().unwrap());
        an_old_session(&store);
        let held = Arc::downgrade(&store);
        drop(store);
        assert_eq!(pack(&held).await.unwrap(), Packing::default());
    }
}
