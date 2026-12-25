use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, LastPage, Page, SessionId, Store, StoreError, TaskSession, TraceEvent,
    Writes,
};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

use super::pages::{newest, settled};
use super::{Change, Cockpit, Trouble};

const RESYNC_DELAY: Duration = Duration::from_millis(400);
const WRITTEN_WITHIN: Duration = Duration::from_millis(100);

#[derive(Default)]
pub(super) struct Resync {
    writes: Option<Writes>,
    is_going: bool,
    once_more: bool,
}

fn whole(events: Vec<TraceEvent>) -> LastPage {
    LastPage {
        page: Page {
            events,
            begins_at: None,
        },
        ..LastPage::default()
    }
}

impl Cockpit {
    pub fn use_store(&mut self, store: Arc<Store>, cx: &mut Context<Self>) {
        self.store = Some(store);
        self.read_unsent(cx);
        self.hydrate_pins(cx);
        self.refresh_earlier(cx);
        for shown in self.in_columns() {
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
        self.look_for_earlier(id);
        self.read_what_was_before(id, cx);
        self.read_the_proof(id, cx);
        if shown || !self.loaded.insert(id) {
            return;
        }
        let read = cx.background_spawn(async move { newest(&store, id) });
        cx.spawn(async move |this, cx| match read.await {
            Ok(last) => {
                this.update(cx, |this, cx| this.show_history(id, last, cx))
                    .ok();
            }
            Err(error) => {
                this.update(cx, |this, cx| {
                    this.loaded.remove(&id);
                    this.store_failed(
                        &error,
                        Trouble::new(
                            "history",
                            say::cockpit::session_history_could_not(),
                            say::cockpit::open_session_again_to(),
                        ),
                        cx,
                    );
                })
                .ok();
            }
        })
        .detach();
    }

    fn show_history(&mut self, id: SessionId, last: LastPage, cx: &mut Context<Self>) {
        let shown = self
            .state
            .timeline(id)
            .is_some_and(|timeline| !timeline.is_empty());
        if shown {
            self.look_for_earlier(id);
            return;
        }
        if last.page.events.is_empty() {
            return;
        }
        self.pages.opens(id, &last);
        let LastPage {
            page,
            crew,
            steps,
            outputs,
            ..
        } = last;
        let batch = settled(page.events)
            .map(|event| BusRecv::Event(BusEvent::Trace(event)))
            .collect();
        self.receive(batch, cx);
        self.state.know_what_was_before(id, crew, steps, outputs);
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
        let begins_at = |id| (id, self.pages.begins_at(id));
        let shown: Vec<_> = self.in_columns().map(begins_at).collect();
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
            let mut traces = Vec::with_capacity(shown.len());
            for (id, begins_at) in shown {
                let last = match begins_at {
                    Some(begins_at) => store.last_page_from(id, begins_at)?,
                    None => whole(store.trace_events(id)?),
                };
                traces.push((id, last));
            }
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
                    Ok((sessions, traces, _)) => this.repair(sessions, traces, cx),
                    Err(error) => {
                        this.store_failed(
                            &error,
                            Trouble::new(
                                "history",
                                say::cockpit::session_history_could_not(),
                                say::cockpit::restart_usta_if_list(),
                            ),
                            cx,
                        );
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
        traces: Vec<(SessionId, LastPage)>,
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
        for (id, last) in traces {
            let Some(is_cut) = self.state.retell(id, last) else {
                continue;
            };
            if is_cut {
                self.begins_anew(id);
            }
            cx.emit(Change::TimelineTrimmed(id));
            cx.notify();
        }
    }
}
