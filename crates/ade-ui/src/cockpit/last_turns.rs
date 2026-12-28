use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{AgentStatus, SessionId, Store, TaskSession, Timeline};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;
use crate::signal::Turn;

const MOST: usize = 600;

#[derive(Default)]
pub(super) struct LastTurns {
    asked: HashSet<SessionId>,
}

fn stored(store: &Store, session: SessionId) -> Option<Turn> {
    let events = store.last_turn(session, MOST);
    let events = events
        .inspect_err(|error| tracing::warn!(%error, "the last turn of a session was not read"))
        .ok()?;
    let told = Timeline::from_events(events.into_iter().map(Arc::new));
    Some(Turn::of(&told)).filter(Turn::reaches_its_request)
}

impl Cockpit {
    fn rests_with_a_turn_out_of_memory(&self, session: &TaskSession) -> bool {
        let is_asked = session.agent_status == AgentStatus::NeedsYou;
        let rests = self.state.is_open(session) && !is_asked && !session.main_agent_works();
        let timeline = self.state.timeline(session.id);
        let turn = rests.then(|| self.turns.of(session.id, timeline));
        rests
            && !turn
                .flatten()
                .is_some_and(|turn| turn.reaches_its_request())
    }

    pub(super) fn reads_the_last_turns(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let sessions = self.state.sessions().iter();
        let unread = sessions.filter(|session| {
            !self.last_turns.asked.contains(&session.id)
                && self.rests_with_a_turn_out_of_memory(session)
        });
        let unread: Vec<SessionId> = unread.map(|session| session.id).collect();
        if unread.is_empty() {
            return;
        }
        self.last_turns.asked.extend(&unread);
        let read = cx.background_spawn(async move {
            let unread = unread.into_iter();
            let read = unread.filter_map(|session| Some((session, stored(&store, session)?)));
            read.collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                for (session, turn) in read {
                    if this.last_turns.asked.contains(&session) {
                        this.turns.learns(session, turn);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn reads_the_last_turns_anew(&mut self) {
        self.last_turns.asked.clear();
        self.turns.forget_what_was_stored();
    }

    pub(super) fn forgets_the_last_turn(&mut self, session: SessionId) {
        self.last_turns.asked.remove(&session);
    }
}
