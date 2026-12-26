use std::collections::HashSet;

use ade_core::{AgentKind, SessionId, TaskSession, time};
use chrono::TimeDelta;
use gpui_kit::Context;

use super::Cockpit;
use super::commands::nothing_was_said;

const STAYS_FOR: TimeDelta = TimeDelta::days(3);

#[derive(Debug, Default)]
pub(super) struct LeftOpen(HashSet<SessionId>);

impl LeftOpen {
    pub(super) fn has(&self, session: &TaskSession) -> bool {
        (self.0.contains(&session.id) || session.was_let_go())
            && !session.archived
            && time::now() - session.updated_at < STAYS_FOR
    }

    pub(super) fn hear(&mut self, session: &TaskSession) {
        if session.is_active() || session.archived {
            self.0.remove(&session.id);
        }
    }
}

fn has_begun(session: &TaskSession) -> bool {
    session.agent == AgentKind::Claude && !session.prompt.is_empty() && !nothing_was_said(session)
}

impl Cockpit {
    pub fn restore_left_open(&mut self, left: Vec<SessionId>, cx: &mut Context<Self>) {
        self.state.left_open = LeftOpen(left.into_iter().collect());
        cx.notify();
    }

    pub fn open_now(&self) -> Vec<SessionId> {
        let sessions = self.state.sessions().iter();
        let mut open: Vec<SessionId> = sessions
            .filter(|session| match session.is_active() {
                true => has_begun(session),
                false => self.state.left_open.has(session),
            })
            .map(|session| session.id)
            .collect();
        if self.store.is_none() {
            open.extend(self.state.left_open.0.iter().copied());
        }
        open.sort();
        open.dedup();
        open
    }
}
