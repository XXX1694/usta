use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, Cause, EventBus, GateStatus, Recorder, Store, TaskSession, Trouble,
    spawn_recorder,
};
use anyhow::{Context as _, Result};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

const FILE_NAME: &str = "usta.db";
const RESTORED_SESSIONS: usize = 48;
const ENDED_WITH_USTA: &str = "Ended when Usta quit";

pub fn default_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(data_directory(&home).join(FILE_NAME))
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

pub struct Stored {
    pub store: Arc<Store>,
    pub recorder: Recorder,
}

pub fn home_of(store: &Path) -> PathBuf {
    store
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

pub fn start(runtime: &Handle, bus: EventBus, path: PathBuf) -> JoinHandle<Result<Stored>> {
    let heard = bus.subscribe();
    runtime.spawn_blocking(move || {
        let store = open(&path)?;
        close_requests(&store);
        restore(&store, &bus).with_context(|| format!("reading {}", path.display()))?;
        let recorder = spawn_recorder(Arc::clone(&store), heard);
        Ok(Stored { store, recorder })
    })
}

pub async fn put_away(stored: Arc<Stored>) -> bool {
    let saved = stored.recorder.flush().await;
    close_requests(&stored.store) && saved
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

fn open(path: &Path) -> Result<Arc<Store>> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .with_context(|| format!("creating {}", folder.display()))?;
    }
    let store = Store::open(path).with_context(|| format!("opening {}", path.display()))?;
    Ok(Arc::new(store))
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
        session.agent_status = match cut {
            Some(_) => AgentStatus::Failed,
            None => AgentStatus::Done,
        };
        session.activity = Some(match &cut {
            Some(trouble) => trouble.cause.brief().to_owned(),
            None => ENDED_WITH_USTA.to_owned(),
        });
        session.trouble = cut;
        session.attention = None;
    }
    if session.gate_status == GateStatus::Running {
        session.gate_status = GateStatus::NotRun;
    }
    session
}
