mod force;
mod given;
mod rows;
mod when;

pub(super) use given::Given;
pub use rows::{queue_list, queue_row};
pub(super) use rows::{queued_rows, send_now};

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;

use ade_core::{AgentStatus, SessionId, TaskSession};
use gpui_kit::Context;

use super::SessionView;
use crate::cockpit::Wait;
use crate::motion;
use crate::tokens::waits;

fn takes_messages(session: &TaskSession) -> bool {
    match session.agent_status {
        AgentStatus::Idle | AgentStatus::ReadyForReview | AgentStatus::GateFailed => true,
        AgentStatus::Working => !session.main_agent_works(),
        _ => false,
    }
}

fn flush_after_settle(cx: &mut Context<SessionView>) {
    let pause = cx.background_executor().timer(waits::QUEUE_SETTLES);
    cx.spawn(async move |this, cx| {
        pause.await;
        this.update(cx, |view, cx| {
            view.flush_queue(cx);
            cx.notify();
        })
        .ok();
    })
    .detach();
}

struct Queued {
    id: u64,
    text: String,
}

#[derive(Default)]
pub(super) struct QueueState {
    pending: HashMap<SessionId, VecDeque<Queued>>,
    next: u64,
    awaiting: HashMap<SessionId, Instant>,
    held: HashSet<SessionId>,
    given: HashMap<SessionId, Given>,
}

impl QueueState {
    fn wrapped(&mut self, text: &str) -> Queued {
        let id = self.next;
        self.next += 1;
        Queued {
            id,
            text: text.trim().to_owned(),
        }
    }
}

impl SessionView {
    pub(super) fn queue_or_submit(
        &mut self,
        text: &str,
        now: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self.shown else {
            return false;
        };
        let waits = self.cockpit.read(cx).waits_for(session, cx);
        let cannot_go = waits.is_some_and(Wait::is_firm);
        if now && self.forces(session, text, cx) {
            return true;
        }
        let goes_later = self.goes_later(session, cx).is_some();
        if text.trim().is_empty() || !(cannot_go || goes_later && !now) {
            let sent = self.submit(text, cx);
            if sent && !self.queue.pending.contains_key(&session) {
                self.queue.held.remove(&session);
            }
            let found_a_question = !sent
                && !text.trim().is_empty()
                && self
                    .cockpit
                    .read(cx)
                    .waits_for(session, cx)
                    .is_some_and(Wait::is_firm);
            if !found_a_question {
                return sent;
            }
        }
        self.queue_for(session, text, cx);
        true
    }

    pub(crate) fn queue_for(&mut self, session: SessionId, text: &str, cx: &mut Context<Self>) {
        let queued = self.queue.wrapped(text);
        let pending = self.queue.pending.entry(session).or_default();
        pending.push_back(queued);
        self.count_queued(session, cx);
        self.flush_queue(cx);
        cx.notify();
    }

    pub(super) fn queue_first(&mut self, session: SessionId, text: &str, cx: &mut Context<Self>) {
        let queued = self.queue.wrapped(text);
        let pending = self.queue.pending.entry(session).or_default();
        if pending
            .front()
            .is_none_or(|first| first.text != queued.text)
        {
            pending.push_front(queued);
        }
        self.queue.held.remove(&session);
        self.count_queued(session, cx);
        cx.notify();
    }

    pub(super) fn queue_again(
        &mut self,
        session: SessionId,
        texts: &[String],
        cx: &mut Context<Self>,
    ) {
        if texts.is_empty() || self.queue.pending.contains_key(&session) {
            return;
        }
        let queued: VecDeque<Queued> = texts.iter().map(|text| self.queue.wrapped(text)).collect();
        self.queue.pending.insert(session, queued);
        self.count_queued(session, cx);
    }

    fn queue_goes_first(&self, session: SessionId, cx: &Context<Self>) -> bool {
        self.queue.pending.contains_key(&session)
            && !self.queue.held.contains(&session)
            && self.cockpit.read(cx).send_block_for(session, cx).is_none()
    }

    pub fn queued(&self, session: SessionId) -> Vec<String> {
        self.queue
            .pending
            .get(&session)
            .map(|pending| pending.iter().map(|queued| queued.text.clone()).collect())
            .unwrap_or_default()
    }

    pub(super) fn queued_first(&self, text: &str) -> Vec<(SessionId, u64)> {
        let firsts = self.queue.pending.iter();
        firsts
            .filter_map(|(session, pending)| Some((*session, pending.front()?)))
            .filter(|(_, first)| first.text == text)
            .map(|(session, first)| (session, first.id))
            .collect()
    }

    pub(super) fn unqueue(&mut self, session: SessionId, id: u64, cx: &mut Context<Self>) {
        if let Some(pending) = self.queue.pending.get_mut(&session) {
            pending.retain(|queued| queued.id != id);
        }
        self.drop_emptied();
        self.count_queued(session, cx);
        cx.notify();
    }

    pub(super) fn last_in_the_queue(&self) -> Option<(u64, &str)> {
        let last = self.queue.pending.get(&self.shown?)?.back()?;
        Some((last.id, last.text.as_str()))
    }

    pub(super) fn flush_queue(&mut self, cx: &mut Context<Self>) {
        let waiting: Vec<SessionId> = self
            .queue
            .pending
            .iter()
            .filter(|(_, pending)| !pending.is_empty())
            .map(|(session, _)| *session)
            .collect();
        let ready: Vec<SessionId> = waiting
            .into_iter()
            .filter(|session| self.queue_may_send(*session, cx))
            .collect();
        for session in ready {
            self.send_next(session, cx);
        }
    }

    pub(super) fn forget_queue(&mut self, session: SessionId) {
        self.queue.pending.remove(&session);
        self.queue.awaiting.remove(&session);
        self.queue.held.remove(&session);
        self.queue.given.remove(&session);
    }

    fn count_queued(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.sets_the_first(session, cx);
        self.keep_unsent(session, cx);
        let count = self.queue.pending.get(&session).map_or(0, VecDeque::len);
        self.cockpit
            .update(cx, |cockpit, _| cockpit.note_queued(session, count));
    }

    pub(super) fn hold_queue(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.queue.pending.contains_key(&session) {
            self.queue.held.insert(session);
            self.keep_unsent(session, cx);
        }
    }

    pub(super) fn queue_is_held(&self, session: SessionId) -> bool {
        self.queue.held.contains(&session)
    }

    fn send_queued_now(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.send_next(session, cx) {
            self.queue.held.remove(&session);
        }
        cx.notify();
    }

    fn send_next(&mut self, session: SessionId, cx: &mut Context<Self>) -> bool {
        let Some(queued) = self
            .queue
            .pending
            .get_mut(&session)
            .and_then(|pending| pending.pop_front())
        else {
            return false;
        };
        let sent = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.send_prompt_to(session, &queued.text, cx)
        });
        if sent {
            self.queue.awaiting.insert(session, motion::now(cx));
            flush_after_settle(cx);
            self.note_sent(session, &queued.text, cx);
            self.drop_emptied();
        } else if let Some(pending) = self.queue.pending.get_mut(&session) {
            pending.push_front(queued);
        }
        self.count_queued(session, cx);
        sent
    }

    fn drop_emptied(&mut self) {
        let QueueState { pending, held, .. } = &mut self.queue;
        pending.retain(|session, pending| {
            let kept = !pending.is_empty();
            if !kept {
                held.remove(session);
            }
            kept
        });
    }

    fn queue_may_send(&mut self, session: SessionId, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        let Some(shown) = cockpit.state().session(session) else {
            return false;
        };
        if shown.main_agent_works() {
            self.queue.awaiting.remove(&session);
        }
        let is_busy = !takes_messages(shown) || cockpit.is_being_typed_to(session);
        if is_busy || self.queue.held.contains(&session) {
            return false;
        }
        let now = motion::now(cx);
        let settled = self
            .queue
            .awaiting
            .get(&session)
            .is_none_or(|sent| now.saturating_duration_since(*sent) >= waits::QUEUE_SETTLES);
        settled
            && cockpit.waits_for(session, cx).is_none()
            && cockpit.send_block_for(session, cx).is_none()
    }
}
