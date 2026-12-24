use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, BusRecv, SessionId, Store, StoreError, TaskSession, TraceEvent, Writes};
use gpui_kit::{AppContext as _, Context};

use super::{Change, Cockpit, Trouble};

const UNREAD: &str = "The session history could not be read";
const OPEN_AGAIN: &str = "Open the session again to retry.";
const RESTART: &str = "Restart Usta if the list looks wrong.";
const RESYNC_DELAY: Duration = Duration::from_millis(400);
const WRITTEN_WITHIN: Duration = Duration::from_millis(100);

#[derive(Default)]
pub(super) struct Resync {
    writes: Option<Writes>,
    is_going: bool,
    once_more: bool,
}

impl Cockpit {
    pub fn use_store(&mut self, store: Arc<Store>, cx: &mut Context<Self>) {
        self.store = Some(store);
        self.read_unsent(cx);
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
                this.update(cx, |this, cx| {
                    this.loaded.remove(&id);
                    this.store_failed(&error, Trouble::new("history", UNREAD, OPEN_AGAIN), cx);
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

    pub fn reads_after(&mut self, writes: Writes) {
        self.resync.writes = Some(writes);
    }

    pub(super) fn resync(&mut self, cx: &mut Context<Self>) {
        self.read_anew(false, cx);
    }

    fn read_anew(&mut self, once_written: bool, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        if std::mem::replace(&mut self.resync.is_going, true) {
            self.resync.once_more = true;
            return;
        }
        let writes = self.resync.writes.clone();
        let clock = cx.background_executor().clone();
        let shown = self.selected;
        let read = cx.background_spawn(async move {
            clock.timer(RESYNC_DELAY).await;
            let is_behind = match &writes {
                Some(writes) if once_written => {
                    while !writes.flush().await && !writes.is_over() {
                        clock.timer(RESYNC_DELAY).await;
                    }
                    false
                }
                Some(writes) => {
                    tokio::select! {
                        biased;
                        is_written = writes.flush() => !is_written,
                        () = clock.timer(WRITTEN_WITHIN) => true,
                    }
                }
                None => false,
            };
            let sessions = store.sessions()?;
            let traces = match shown {
                Some(id) => store.trace_events(id)?,
                None => Vec::new(),
            };
            Ok::<_, StoreError>((sessions, traces, is_behind))
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                this.resync.is_going = false;
                let is_behind = matches!(read, Ok((_, _, true)));
                if std::mem::take(&mut this.resync.once_more) || is_behind {
                    this.read_anew(is_behind, cx);
                }
                match read {
                    Ok((sessions, traces, _)) => this.repair(sessions, shown, traces, cx),
                    Err(error) => {
                        this.store_failed(&error, Trouble::new("history", UNREAD, RESTART), cx);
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
        shown: Option<SessionId>,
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
        self.skipped = 0;
        self.receive(batch, cx);
        if let Some(id) = shown
            && self.state.retell(id, traces)
        {
            cx.emit(Change::TimelineTrimmed(id));
            cx.notify();
        }
    }
}
