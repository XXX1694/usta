use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{AgentStatus, SessionId, Store, TaskSession, Timeline};
use gpui_kit::{AppContext as _, Context};

use super::{Change, Cockpit};
use crate::signal::Turn;

const MOST: usize = 600;

#[derive(Default)]
pub(super) struct LastTurns {
    asked: HashMap<SessionId, u64>,
    reads: u64,
}

fn stored(store: &Store, session: SessionId) -> Option<Turn> {
    let events = store.last_turn(session, MOST);
    let events = events
        .inspect_err(|error| tracing::warn!(%error, "the last turn of a session was not read"))
        .ok()?;
    let told = Timeline::from_events(events.into_iter().map(Arc::new));
    Some(Turn::of(&told)).filter(Turn::is_told_whole)
}

impl Cockpit {
    fn rests_with_a_turn_out_of_memory(&self, session: &TaskSession) -> bool {
        let is_asked = session.agent_status == AgentStatus::NeedsYou;
        let rests = self.state.is_open(session) && !is_asked && !session.main_agent_works();
        let timeline = self.state.timeline(session.id);
        let turn = rests.then(|| self.turns.of(session.id, timeline));
        rests && !turn.flatten().is_some_and(|turn| turn.is_told_whole())
    }

    pub(super) fn asks_for_the_last_turns(&mut self) -> Option<(u64, Vec<SessionId>)> {
        let sessions = self.state.sessions().iter();
        let unread = sessions.filter(|session| {
            !self.last_turns.asked.contains_key(&session.id)
                && self.rests_with_a_turn_out_of_memory(session)
        });
        let unread: Vec<SessionId> = unread.map(|session| session.id).collect();
        if unread.is_empty() {
            return None;
        }
        self.last_turns.reads += 1;
        let read = self.last_turns.reads;
        let asked = unread.iter().map(|session| (*session, read));
        self.last_turns.asked.extend(asked);
        Some((read, unread))
    }

    pub(super) fn hears_the_last_turns(
        &mut self,
        read: u64,
        told: Vec<(SessionId, Turn)>,
        cx: &mut Context<Self>,
    ) {
        for (session, turn) in told {
            if self.last_turns.asked.get(&session) == Some(&read) {
                self.turns.learns(session, turn);
            }
        }
        cx.notify();
    }

    pub(super) fn reads_the_last_turns(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let Some((read, unread)) = self.asks_for_the_last_turns() else {
            return;
        };
        let told = cx.background_spawn(async move {
            let unread = unread.into_iter();
            let told = unread.filter_map(|session| Some((session, stored(&store, session)?)));
            told.collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let told = told.await;
            this.update(cx, |this, cx| this.hears_the_last_turns(read, told, cx))
                .ok();
        })
        .detach();
    }

    pub(super) fn follows_the_last_turns(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        let mut reads = false;
        for change in changes {
            match change {
                Change::TimelineTrimmed(session) => self.forgets_the_last_turn(*session),
                Change::Session(_) => {}
                _ => continue,
            }
            reads = true;
        }
        if reads {
            self.reads_the_last_turns(cx);
        }
    }

    pub(super) fn reads_the_last_turns_anew(&mut self) {
        self.last_turns.asked.clear();
        self.turns.forget_what_was_stored();
    }

    pub(super) fn forgets_the_last_turn(&mut self, session: SessionId) {
        self.last_turns.asked.remove(&session);
        self.turns.forgets_what_was_stored_of(session);
    }
}

#[cfg(test)]
mod tests;
