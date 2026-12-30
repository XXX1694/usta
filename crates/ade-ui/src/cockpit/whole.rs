use std::sync::Arc;

use ade_core::{SessionId, StoreError, Timeline, TraceEvent};

use super::Cockpit;

pub struct WholeChat {
    pub told: Timeline,
    pub lacks: Option<StoreError>,
}

impl Cockpit {
    pub fn whole_chat(&self, id: SessionId) -> impl FnOnce() -> WholeChat + Send + 'static {
        let store = self.store();
        let timeline = self.state().timeline(id).into_iter();
        let live: Vec<Arc<TraceEvent>> = timeline
            .flat_map(|told| told.told_events().cloned())
            .collect();
        move || {
            let mut told = Timeline::from_events(live);
            let stored = store.map_or(Ok(Vec::new()), |store| store.trace_events(id));
            let lacks = match stored {
                Ok(stored) => {
                    told.retell(stored);
                    None
                }
                Err(error) => {
                    tracing::warn!(%error, "a conversation could not be read whole");
                    Some(error)
                }
            };
            WholeChat { told, lacks }
        }
    }
}
