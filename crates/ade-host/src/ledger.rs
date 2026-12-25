use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{
    BusEvent, EventBus, Listening, Listens, Recorder, SessionChange, SessionId, Store, StoreAsk,
    StoreError, StoreTrouble, TaskSession, Tidies, spawn_recorder,
};
use tokio::sync::watch;
use tokio::task::spawn_blocking;

use crate::queue::picks_up_the_messages;
use crate::wire::NotWritten;

type Sessions = Arc<Mutex<HashMap<SessionId, Arc<TaskSession>>>>;

pub(crate) struct Ledger {
    bus: EventBus,
    store: Arc<Store>,
    recorder: Recorder,
    sessions: Sessions,
    _hears: Listening,
    _tidies: Tidies,
    _listens: Listens,
}

fn held(sessions: &Sessions) -> MutexGuard<'_, HashMap<SessionId, Arc<TaskSession>>> {
    sessions.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn not_written(error: &StoreError) -> NotWritten {
    NotWritten {
        trouble: error.trouble(),
        is_damage: error.is_damage_of_the_file(),
        said: error.to_string(),
    }
}

fn broken(error: impl ToString) -> NotWritten {
    NotWritten {
        trouble: StoreTrouble::Unknown,
        is_damage: false,
        said: error.to_string(),
    }
}

fn opened(file: &std::path::Path, copy_begins: &mut dyn FnMut()) -> Result<Store, StoreError> {
    let store = Store::open_telling(file, copy_begins)?;
    store.close_requests()?;
    picks_up_the_messages(&store)?;
    let rested = store.put_the_living_to_rest()?;
    if rested > 0 {
        tracing::warn!(count = rested, "sessions were cut when the last host ended");
    }
    Ok(store)
}

impl Ledger {
    pub(crate) async fn opens(
        file: PathBuf,
        bus: &EventBus,
        mut copy_begins: impl FnMut() + Send + 'static,
    ) -> Result<Self, NotWritten> {
        let heard = bus.record();
        let store = spawn_blocking(move || opened(&file, &mut copy_begins))
            .await
            .map_err(broken)?
            .map_err(|error| not_written(&error))?;
        let store = Arc::new(store);
        let sessions = Sessions::default();
        let known = Arc::clone(&sessions);
        let hears = bus.listen(move |event| match event {
            BusEvent::Session(session) => {
                held(&known).insert(session.id, Arc::clone(session));
            }
            BusEvent::SessionDeleted(id) => {
                held(&known).remove(id);
            }
            _ => {}
        });
        Ok(Self {
            bus: bus.clone(),
            recorder: spawn_recorder(Arc::clone(&store), heard),
            sessions,
            _hears: hears,
            _tidies: Tidies::over(&store),
            _listens: Listens::to(&store),
            store,
        })
    }

    pub(crate) async fn knows(&self, id: SessionId) -> bool {
        self.learns(id).await;
        held(&self.sessions).contains_key(&id)
    }

    async fn learns(&self, id: SessionId) {
        if held(&self.sessions).contains_key(&id) {
            return;
        }
        let store = Arc::clone(&self.store);
        match spawn_blocking(move || store.session(id)).await {
            Ok(Ok(Some(session))) => {
                let mut sessions = held(&self.sessions);
                sessions.entry(id).or_insert_with(|| Arc::new(session));
            }
            Ok(Ok(None)) => {}
            Ok(Err(error)) => tracing::error!(%error, "a session cannot be read"),
            Err(error) => tracing::error!(%error, "a session cannot be read"),
        }
    }

    pub(crate) async fn changes(&self, id: SessionId, change: &SessionChange) {
        self.learns(id).await;
        self.bus.publish_made(|| {
            let known = held(&self.sessions).get(&id).cloned()?;
            let session = change.on(&known)?;
            Some(BusEvent::Session(Arc::new(session)))
        });
    }

    pub(crate) async fn writes(&self, ask: StoreAsk) -> Result<(), NotWritten> {
        if ask == StoreAsk::Flush {
            let refused = || broken("the last events are not written yet");
            let is_written = self.recorder.flush().await;
            return is_written.then_some(()).ok_or_else(refused);
        }
        let store = Arc::clone(&self.store);
        let marked = match &ask {
            StoreAsk::Marks { session } => Some(session.clone()),
            _ => None,
        };
        spawn_blocking(move || store.does(&ask))
            .await
            .map_err(broken)?
            .map_err(|error| not_written(&error))?;
        if let Some(marked) = marked {
            self.marks(&marked).await;
        }
        Ok(())
    }

    async fn marks(&self, marked: &TaskSession) {
        self.learns(marked.id).await;
        self.bus.publish_made(|| {
            let known = held(&self.sessions).get(&marked.id).cloned()?;
            let mut session = TaskSession::clone(&known);
            session.keep_marks(marked);
            Some(BusEvent::Session(Arc::new(session)))
        });
    }

    pub(crate) fn living(&self) -> Vec<Arc<TaskSession>> {
        let sessions = held(&self.sessions);
        let living = sessions.values().filter(|session| session.is_active());
        living.cloned().collect()
    }

    pub(crate) fn store(&self) -> Arc<Store> {
        Arc::clone(&self.store)
    }

    pub(crate) fn outage(&self) -> watch::Receiver<Option<StoreTrouble>> {
        self.recorder.outage()
    }

    pub(crate) async fn closes(&self) {
        if !self.recorder.flush().await {
            tracing::error!("the last events are not written");
        }
        let store = Arc::clone(&self.store);
        let closed = spawn_blocking(move || {
            store.close_requests()?;
            store.put_the_living_to_rest()
        });
        if let Ok(Err(error)) = closed.await {
            tracing::warn!(%error, "the sessions of this host stay open in the store");
        }
    }
}
