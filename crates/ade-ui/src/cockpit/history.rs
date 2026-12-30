use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Recalls;
use ade_core::{
    BusEvent, BusRecv, LastPage, Page, SessionId, Store, StoreError, TaskSession, TraceEvent,
    Writes,
};
use ade_host::{Link, card_of};
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Window};

use super::pages::newest;
use super::{Change, Cockpit, Trouble};
use crate::pen::Pen;

const BACK_WITHIN: Duration = Duration::from_secs(5);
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
    pub fn agents_recall(&mut self, recalls: Recalls) {
        if let Some(store) = &self.store {
            recalls.reads(Arc::clone(store));
        }
        self.keeping.recalls = Some(recalls);
    }

    pub fn use_store(&mut self, store: Arc<Store>, cx: &mut Context<Self>) {
        if let Some(recalls) = &self.keeping.recalls {
            recalls.reads(Arc::clone(&store));
        }
        self.read_the_prs(Arc::clone(&store), cx);
        self.pen = Some(Pen::Own(Arc::clone(&store)));
        self.store = Some(store);
        self.lends_the_rulebook();
        self.read_unsent(cx);
        self.recalls_own_words(cx);
        self.read_the_ports(cx);
        self.read_the_bases(cx);
        self.hydrate_pins(cx);
        self.refresh_earlier(cx);
        for shown in self.in_use() {
            self.load_history(shown, cx);
        }
        self.reads_what_tasks_took(cx);
        self.reads_the_lines(cx);
        self.reads_the_last_turns(cx);
        for root in self.roots_read() {
            self.learns_the_edits(&root, cx);
        }
    }

    fn tells_when_the_host_is_away(&mut self, host: &Link, cx: &mut Context<Self>) {
        let mut trouble = host.trouble();
        self.keeping._host = cx.spawn(async move |this, cx| {
            while trouble.wait_for(Option::is_some).await.is_ok() {
                cx.background_executor().timer(BACK_WITHIN).await;
                if trouble.borrow_and_update().is_none() {
                    continue;
                }
                let told = Trouble::new("host-away", say::host::away(), say::host::tries_again());
                let is_told = this.update(cx, |this, cx| this.report(told, cx));
                let is_back = trouble.wait_for(Option::is_none).await;
                if is_told.is_err() || is_back.is_err() {
                    return;
                }
            }
        });
    }

    pub fn write_at_the_host(&mut self, host: Arc<Link>, cx: &mut Context<Self>) {
        self.tells_when_the_host_is_away(&host, cx);
        let (mut missed, mut lost) = (host.missed(), host.lost());
        self.keeping._lost = cx.spawn(async move |this, cx| {
            let mut told = 0;
            while lost.changed().await.is_ok() {
                let all = lost.borrow_and_update().clone();
                let new = all.get(told..).unwrap_or_default();
                told = all.len();
                if this.update(cx, |this, cx| this.lost(new, cx)).is_err() {
                    return;
                }
            }
        });
        self.pen = Some(Pen::AtTheHost(host));
        self.state.goes_on_since_the_host_began();
        self.keeping._missed = cx.spawn(async move |this, cx| {
            while missed.changed().await.is_ok() {
                if this.update(cx, |this, cx| this.resync(cx)).is_err() {
                    return;
                }
            }
        });
    }

    fn lost(&mut self, words: &[BusEvent], cx: &mut Context<Self>) {
        for word in words {
            let BusEvent::Reply(reply) = word else {
                continue;
            };
            if let Some(request) = reply.request_id() {
                self.may_be_answered_again(request);
            }
            let session = reply.session_id();
            let is_asked = |row: &&Arc<TraceEvent>| {
                row.awaits_user() && card_of(row).map(|(number, _)| number) == reply.request_id()
            };
            let timeline = self.state.timeline(session);
            let card = timeline.and_then(|timeline| timeline.told_events().find(is_asked));
            if let Some(card) = card.map(|card| card.id) {
                cx.emit(Change::AnswerLost(card));
                let key = format!("lost-answer-{session}");
                self.report(
                    Trouble::new(key, say::host::answer_lost(), say::host::answer_again()),
                    cx,
                );
            }
        }
    }

    pub fn finds_what_runs_at(
        &mut self,
        host: &Arc<Link>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for seen in host.there() {
            self.terminals.update(cx, |terminals, cx| {
                terminals.finds(host, seen, window, cx);
            });
        }
        cx.notify();
    }

    pub(super) fn load_history(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.learn_the_points(id, cx);
        self.learns_who_committed(id, cx);
        let Some(store) = self.store.clone() else {
            return;
        };
        let shown = self.shows_something_of(id);
        self.look_for_earlier(id);
        self.read_what_was_before(id, cx);
        self.read_the_proof(id, cx);
        self.reads_these_lines(&[id], cx);
        if shown && !self.is_at_a_host() || !self.loaded.insert(id) {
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
        let shown = self.shows_something_of(id);
        if shown && !self.is_at_a_host() {
            self.look_for_earlier(id);
            return;
        }
        if last.page.events.is_empty() {
            return;
        }
        self.pages.opens(id, &last);
        if shown {
            return self.retell(id, last, cx);
        }
        let LastPage {
            page,
            crew,
            steps,
            outputs,
            ..
        } = last;
        let events = page.events.into_iter().map(self.state.as_it_stands(id));
        let batch = events
            .map(|event| BusRecv::Event(BusEvent::Trace(Arc::new(event))))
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
        let shown: Vec<_> = self.in_use().map(begins_at).collect();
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
            self.retell(id, last, cx);
        }
    }

    fn retell(&mut self, id: SessionId, stored: LastPage, cx: &mut Context<Self>) {
        let Some(is_cut) = self.state.retell(id, stored) else {
            return;
        };
        if is_cut {
            self.begins_anew(id);
        }
        cx.emit(Change::TimelineTrimmed(id));
        cx.notify();
    }

    pub(crate) fn has_its_history(&self) -> bool {
        self.store.is_some()
    }

    pub(crate) fn is_at_a_host(&self) -> bool {
        self.pen.as_ref().is_some_and(Pen::is_at_the_host)
    }

    pub(crate) fn has_a_queue(&self) -> bool {
        self.is_at_a_host() || !self.state.queue().tasks().is_empty()
    }

    fn shows_something_of(&self, id: SessionId) -> bool {
        let timeline = self.state.timeline(id);
        timeline.is_some_and(|timeline| !timeline.is_empty())
    }
}
