use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, BusRecv, SessionId, Store, StoreError, TaskSession, TraceEvent};
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, Trouble};

const UNREAD: &str = "The session history could not be read";
const RESYNC_DELAY: Duration = Duration::from_millis(400);

impl Cockpit {
    pub fn use_store(&mut self, store: Arc<Store>, cx: &mut Context<Self>) {
        self.store = Some(store);
        self.hydrate_pins(cx);
        self.refresh_earlier(cx);
        if let Some(shown) = self.selected {
            self.load_history(shown, cx);
        }
    }

    pub(super) fn load_history(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let shown = self
            .state
            .timeline(id)
            .is_some_and(|timeline| !timeline.is_empty());
        if shown || !self.loaded.insert(id) {
            return;
        }
        let read = cx.background_spawn(async move { store.trace_events(id) });
        cx.spawn(async move |this, cx| match read.await {
            Ok(events) => {
                this.update(cx, |this, cx| this.show_history(id, events, cx))
                    .ok();
            }
            Err(error) => {
                tracing::warn!(%error, "the session history could not be read");
                this.update(cx, |this, cx| {
                    this.loaded.remove(&id);
                    let why = format!("Open the session again to retry. {error}");
                    this.report(Trouble::new("history", UNREAD, why), cx);
                })
                .ok();
            }
        })
        .detach();
    }

    fn show_history(&mut self, id: SessionId, events: Vec<TraceEvent>, cx: &mut Context<Self>) {
        let shown = self
            .state
            .timeline(id)
            .is_some_and(|timeline| !timeline.is_empty());
        if shown || events.is_empty() {
            return;
        }
        let batch = events
            .into_iter()
            .map(|event| BusRecv::Event(BusEvent::Trace(Arc::new(event.settled()))))
            .collect();
        self.receive(batch, cx);
    }

    pub(super) fn resync(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        if std::mem::replace(&mut self.resyncing, true) {
            return;
        }
        let shown = self.selected;
        let pause = cx.background_executor().timer(RESYNC_DELAY);
        let read = cx.background_spawn(async move {
            pause.await;
            let sessions = store.sessions()?;
            let traces = match shown {
                Some(id) => store.trace_events(id)?,
                None => Vec::new(),
            };
            Ok::<_, StoreError>((sessions, traces))
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                this.resyncing = false;
                match read {
                    Ok((sessions, traces)) => this.repair(sessions, traces, cx),
                    Err(error) => {
                        tracing::warn!(%error, "the store could not be read after a lag");
                        let why = format!("Restart Usta if the list looks wrong. {error}");
                        this.report(Trouble::new("history", UNREAD, why), cx);
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn repair(
        &mut self,
        sessions: Vec<TaskSession>,
        traces: Vec<TraceEvent>,
        cx: &mut Context<Self>,
    ) {
        let mut batch = Vec::new();
        for session in sessions {
            let fresher = match self.state.session(session.id) {
                Some(known) => known.updated_at < session.updated_at,
                None => session.is_active(),
            };
            if fresher {
                batch.push(BusRecv::Event(BusEvent::Session(Arc::new(session))));
            }
        }
        for trace in traces {
            let known = self
                .state
                .timeline(trace.session_id)
                .and_then(|timeline| timeline.event(trace.id));
            let fresher = match known {
                Some(known) => !known.is_settled() && trace.is_settled(),
                None => true,
            };
            if fresher {
                batch.push(BusRecv::Event(BusEvent::Trace(Arc::new(trace))));
            }
        }
        self.skipped = 0;
        self.receive(batch, cx);
    }
}
