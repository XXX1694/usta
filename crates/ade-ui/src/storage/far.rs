use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use ade_core::{BusEvent, Held, Store, StoreAsk, StoreError, StoreTrouble, Worn, prepare};
use ade_host::Link;
use ade_host::wire::LedgerIs;
use anyhow::{Context as _, Result, bail};
use tokio::task::spawn_blocking;

use super::{KEEPING, RESTORED_SESSIONS, Stored, left_aside};
use crate::pen::Keeps;

const GONE: &str = "the host that keeps the history is gone";

async fn is_open(host: &Link, copy_begins: impl Fn(bool)) -> Result<()> {
    if matches!(*host.ledger().borrow(), LedgerIs::Shut(_)) {
        host.opens_the_ledger_again();
    }
    let mut ledger = host.ledger();
    loop {
        match &*ledger.borrow_and_update() {
            LedgerIs::Open | LedgerIs::Failing(_) => return Ok(()),
            LedgerIs::Opening { copies } => copy_begins(*copies),
            LedgerIs::Shut(shut) => return Err(StoreError::from(shut.clone()).into()),
            LedgerIs::Nowhere => bail!(GONE),
        }
        ledger.changed().await.context(GONE)?;
    }
}

fn shown(store: &Store, host: &Link) -> Result<()> {
    for project in store.projects()? {
        host.tells_here(BusEvent::Project(Arc::new(project)));
    }
    let recent = store.recent_sessions(RESTORED_SESSIONS)?;
    let is_known = |id| recent.iter().any(|known| known.id == id);
    let mut living = store.living_sessions()?;
    for seen in host.there() {
        let is_listed = |id| living.iter().any(|known| known.id == id);
        if let Some(id) = seen.session.filter(|id| !is_listed(*id))
            && let Some(session) = store.session(id)?
        {
            living.push(session);
        }
    }
    living.retain(|session| !is_known(session.id));
    for session in living.into_iter().chain(recent.into_iter().rev()) {
        let session = Worn::as_it_was_kept(session);
        host.tells_here(BusEvent::Session(Arc::new(session)));
    }
    host.asks_for_the_living();
    Ok(())
}

pub(super) async fn reads(
    host: Arc<Link>,
    file: PathBuf,
    copy_begins: impl Fn(bool),
) -> Result<Stored> {
    is_open(&host, copy_begins).await?;
    let shows = Arc::clone(&host);
    let store = spawn_blocking(move || {
        let store = Store::open_at_a_host(&file).inspect_err(|error| {
            if error.trouble() == StoreTrouble::HostIsEarlier {
                shows.is_earlier();
            }
        });
        let store = store.with_context(|| format!("opening {}", file.display()))?;
        shown(&store, &shows).with_context(|| format!("reading {}", file.display()))?;
        Ok::<_, anyhow::Error>((store, left_aside(&file)))
    });
    let (store, aside) = store.await??;
    Ok(Stored {
        store: Arc::new(store),
        recorder: Keeps::AtTheHost(host),
        aside,
        are_requests_closed: AtomicBool::new(true),
        _keepers: None,
    })
}

pub(super) async fn changes_over(
    host: Arc<Link>,
    store: Arc<Store>,
    file: PathBuf,
    held: Held,
) -> Result<Option<PathBuf>> {
    let (own, place) = (Arc::clone(&store), file.clone());
    spawn_blocking(move || {
        let mut held = held;
        for (session, words) in own.unsent().unwrap_or_default() {
            held.unsent.entry(session).or_insert(words);
        }
        prepare(&place, &held)
    })
    .await?
    .context(KEEPING)?;
    let ask = StoreAsk::ChangeOver { file: file.clone() };
    let changed = host.writes(ask).await.map_err(StoreError::from);
    changed.context(KEEPING)?;
    let read = spawn_blocking(move || {
        store.read_anew(&file)?;
        Ok::<_, StoreError>(left_aside(&file))
    });
    read.await?.context(KEEPING)
}
