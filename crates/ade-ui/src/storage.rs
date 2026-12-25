use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ade_core::{
    AgentKind, AgentStatus, Cause, EventBus, GateStatus, Held, Recorder, Store, StoreError,
    StoreTrouble, TaskSession, Trouble, WayBack, disk, go_back, left_aside, renew, spawn_recorder,
    time, way_back,
};
use ade_words::Told;
use anyhow::{Context as _, Result};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;

const FILE_NAME: &str = "usta.db";
const KEEPING: &str = "keeping the old history";
const GOING_BACK: &str = "going back to the copy";
const RESTORED_SESSIONS: usize = 48;

pub fn default_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(data_directory(&home).join(FILE_NAME))
}

pub fn default_journal() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(journal_directory(&home))
}

#[cfg(target_os = "macos")]
fn journal_directory(home: &Path) -> PathBuf {
    home.join("Library/Logs/Usta")
}

#[cfg(not(target_os = "macos"))]
fn journal_directory(home: &Path) -> PathBuf {
    data_directory(home).join("logs")
}

#[cfg(target_os = "macos")]
fn data_directory(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Usta")
}

#[cfg(not(target_os = "macos"))]
fn data_directory(home: &Path) -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"))
        .join("usta")
}

mod listens;
mod tidy;

use listens::Listens;
use tidy::Tidies;

pub struct Stored {
    pub store: Arc<Store>,
    pub recorder: Recorder,
    pub aside: Option<PathBuf>,
    are_requests_closed: AtomicBool,
    _tidies: Tidies,
    _listens: Listens,
}

pub fn home_of(store: &Path) -> PathBuf {
    store
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

pub fn start(runtime: &Handle, bus: EventBus, path: PathBuf) -> JoinHandle<Result<Stored>> {
    start_telling(runtime, bus, path, || {})
}

fn start_telling(
    runtime: &Handle,
    bus: EventBus,
    path: PathBuf,
    mut copy_begins: impl FnMut() + Send + 'static,
) -> JoinHandle<Result<Stored>> {
    let heard = bus.record();
    runtime.spawn_blocking(move || {
        let store = open(&path, &mut copy_begins)?;
        close_requests(&store);
        restore(&store, &bus).with_context(|| format!("reading {}", path.display()))?;
        let recorder = spawn_recorder(Arc::clone(&store), heard);
        let aside = left_aside(&path);
        let tidies = Tidies::over(&store);
        let listens = Listens::to(&store);
        Ok(Stored {
            store,
            recorder,
            aside,
            are_requests_closed: AtomicBool::new(false),
            _tidies: tidies,
            _listens: listens,
        })
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shut {
    pub trouble: StoreTrouble,
    pub said: String,
    pub file: PathBuf,
    pub needs: Option<u64>,
    pub way_back: Option<Box<WayBack>>,
}

impl Shut {
    fn new(error: &anyhow::Error, file: &Path) -> Self {
        let of_the_store = |cause: &(dyn std::error::Error + 'static)| {
            cause.downcast_ref::<StoreError>().map(StoreError::trouble)
        };
        let of_the_disk = |cause: &(dyn std::error::Error + 'static)| {
            cause
                .downcast_ref::<io::Error>()
                .map(StoreTrouble::of_the_disk)
        };
        let trouble = error
            .chain()
            .find_map(|cause| of_the_store(cause).or_else(|| of_the_disk(cause)));
        let needs = error
            .chain()
            .find_map(|cause| match cause.downcast_ref::<StoreError>()? {
                StoreError::NotCopied { needs, .. } => Some(*needs),
                _ => None,
            });
        Self {
            trouble: trouble.unwrap_or(StoreTrouble::Unknown),
            said: format!("{error:#}"),
            file: file.to_owned(),
            needs,
            way_back: None,
        }
    }

    fn because(self, hindrance: &anyhow::Error) -> Self {
        let Self {
            trouble,
            said,
            needs,
            ..
        } = Self::new(hindrance, &self.file);
        tracing::error!(kind = ?trouble, "the way back is closed");
        Self {
            said,
            needs,
            ..self
        }
    }

    fn with_its_way_back(mut self) -> Self {
        if self.trouble == StoreTrouble::Newer {
            self.way_back = way_back(&self.file).map(Box::new);
        }
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opening {
    Again,
    Anew,
    Back(PathBuf),
}

#[derive(Clone)]
pub struct Keeper {
    runtime: Handle,
    bus: EventBus,
    file: PathBuf,
    copies: Arc<watch::Sender<bool>>,
}

impl Keeper {
    pub fn new(runtime: &Handle, bus: EventBus, file: PathBuf) -> Self {
        Self {
            runtime: runtime.clone(),
            bus,
            file,
            copies: Arc::default(),
        }
    }

    pub fn copies(&self) -> watch::Receiver<bool> {
        self.copies.subscribe()
    }

    pub fn open(&self) -> impl Future<Output = Result<Stored, Shut>> + use<> {
        let copies = Arc::clone(&self.copies);
        let copy_begins = move || {
            copies.send_replace(true);
        };
        let (bus, place) = (self.bus.clone(), self.file.clone());
        let opened = start_telling(&self.runtime, bus, place, copy_begins);
        let (runtime, file) = (self.runtime.clone(), self.file.clone());
        async move {
            let opened = opened.await.unwrap_or_else(|error| Err(error.into()));
            let shut = match opened {
                Ok(stored) => return Ok(stored),
                Err(error) => Shut::new(&error, &file),
            };
            let known = shut.clone();
            let looked = runtime.spawn_blocking(move || shut.with_its_way_back());
            Err(looked.await.unwrap_or(known))
        }
    }

    pub fn begin_anew(&self) -> impl Future<Output = Result<Stored, Shut>> + use<> {
        let file = self.file.clone();
        self.clone().changed(
            self.runtime
                .spawn_blocking(move || renew(&file, time::now()).context(KEEPING)),
        )
    }

    pub fn go_back(&self, copy: PathBuf) -> impl Future<Output = Result<Stored, Shut>> + use<> {
        let (keeper, file) = (self.clone(), self.file.clone());
        let went = self
            .runtime
            .spawn_blocking(move || go_back(&file, &copy, time::now()).context(GOING_BACK));
        async move {
            let went = went.await.unwrap_or_else(|error| Err(error.into()));
            let opened = keeper.open().await;
            match (went, opened) {
                (Err(error), Err(stays)) => Err(stays.because(&error)),
                (_, opened) => opened,
            }
        }
    }

    async fn changed(self, changed: JoinHandle<Result<PathBuf>>) -> Result<Stored, Shut> {
        let changed = changed.await.unwrap_or_else(|error| Err(error.into()));
        changed.map_err(|error| Shut::new(&error, &self.file))?;
        self.open().await
    }

    pub fn change_at_work(
        &self,
        store: Arc<Store>,
        held: Held,
    ) -> impl Future<Output = Result<Option<PathBuf>, Shut>> + use<> {
        let (file, place) = (self.file.clone(), self.file.clone());
        let renewed = self.runtime.spawn_blocking(move || {
            store.renew(&file, held, time::now()).context(KEEPING)?;
            Ok(left_aside(&file))
        });
        async move {
            let renewed = renewed.await.unwrap_or_else(|error| Err(error.into()));
            renewed.map_err(|error| Shut::new(&error, &place))
        }
    }
}

pub async fn put_away(stored: Arc<Stored>) -> bool {
    stored.store.tidies_no_more();
    let is_written = stored.recorder.flush().await;
    let are_closed =
        stored.are_requests_closed.load(Ordering::SeqCst) || close_requests(&stored.store);
    stored
        .are_requests_closed
        .store(are_closed, Ordering::SeqCst);
    is_written && are_closed
}

fn close_requests(store: &Store) -> bool {
    match store.close_requests() {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(%error, "requests nobody answered are still in the store");
            false
        }
    }
}

fn open(path: &Path, copy_begins: &mut dyn FnMut()) -> Result<Arc<Store>> {
    let folder = home_of(path);
    disk::create_own_folder(&folder).with_context(|| format!("creating {}", folder.display()))?;
    if is_only_ustas(&folder)
        && let Err(error) = disk::close_folder(&folder)
    {
        tracing::warn!(%error, "the data folder could not be closed to the others on this Mac");
    }
    let store = Store::open_telling(path, copy_begins)
        .with_context(|| format!("opening {}", path.display()))?;
    Ok(Arc::new(store))
}

fn is_only_ustas(folder: &Path) -> bool {
    default_path().is_some_and(|own| own.parent() == Some(folder))
}

pub fn restore(store: &Store, bus: &EventBus) -> Result<()> {
    for project in store.projects()? {
        bus.publish_project(project);
    }
    for session in store.recent_sessions(RESTORED_SESSIONS)?.into_iter().rev() {
        bus.publish_session(rested(session));
    }
    Ok(())
}

fn cut_with_usta(session: &TaskSession) -> Option<Trouble> {
    let known = session.trouble.clone().filter(|known| known.cut_short);
    let was_in_a_turn = session.agent == AgentKind::Claude
        && !session.prompt.is_empty()
        && matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
    known.or(was_in_a_turn.then(|| {
        let mut cut = Trouble::new(Cause::Cut).cutting_short(true);
        cut.since = session.updated_at;
        cut
    }))
}

pub fn rested(mut session: TaskSession) -> TaskSession {
    if session.is_active() {
        let cut = cut_with_usta(&session);
        let rested = matches!(
            session.agent_status,
            AgentStatus::Idle | AgentStatus::ReadyForReview
        );
        let keeps_its_words = rested && !session.prompt.is_empty() && session.activity.is_some();
        let (before, last_heard) = (session.agent_status, session.updated_at);
        session.agent_status = match cut {
            Some(_) => AgentStatus::Failed,
            None => AgentStatus::Done,
        };
        session.may_have_rested_since(before, last_heard);
        match &cut {
            Some(trouble) => session.does(trouble.cause.told()),
            None if keeps_its_words => {}
            None => session.does(Told::EndedWhenUstaQuit),
        }
        session.trouble = cut;
        session.asks_for_nothing();
    }
    if session.gate_status == GateStatus::Running {
        session.gate_status = GateStatus::NotRun;
    }
    session
}
