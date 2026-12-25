use std::sync::Arc;

use ade_core::{Recorder, Store, StoreAsk, StoreError, StoreTrouble};
use ade_host::Link;
use tokio::sync::watch;

#[derive(Clone)]
pub enum Pen {
    Own(Arc<Store>),
    AtTheHost(Arc<Link>),
}

impl Pen {
    pub fn is_at_the_host(&self) -> bool {
        matches!(self, Pen::AtTheHost(_))
    }

    pub async fn writes(self, ask: StoreAsk) -> Result<(), StoreError> {
        match self {
            Pen::Own(store) => store.does(&ask),
            Pen::AtTheHost(link) => Ok(link.writes(ask).await?),
        }
    }
}

pub enum Keeps {
    Own(Recorder),
    AtTheHost(Arc<Link>),
}

impl Keeps {
    pub fn outage(&self) -> watch::Receiver<Option<StoreTrouble>> {
        match self {
            Keeps::Own(recorder) => recorder.outage(),
            Keeps::AtTheHost(link) => link.outage(),
        }
    }

    pub async fn flush(&self) -> bool {
        match self {
            Keeps::Own(recorder) => recorder.flush().await,
            Keeps::AtTheHost(link) => link.settles().await,
        }
    }

    pub fn host(&self) -> Option<Arc<Link>> {
        match self {
            Keeps::Own(_) => None,
            Keeps::AtTheHost(link) => Some(Arc::clone(link)),
        }
    }
}
