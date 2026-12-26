use std::collections::HashMap;

use ade_core::{AgentStatus, SessionId, TaskSession};
use gpui_kit::{Context, Task};

use super::Cockpit;
use crate::tokens::motion::PROOF_WAIT;

#[derive(Default)]
pub(super) struct Settling(HashMap<SessionId, Task<()>>);

fn is_at_work(session: &TaskSession) -> bool {
    session.waits_for_subagents
        || matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        )
}

impl Cockpit {
    pub(super) fn who_is_at_work(&self) -> Vec<SessionId> {
        let sessions = self.state.sessions().iter();
        let at_work = sessions.filter(|session| is_at_work(session));
        at_work.map(|session| session.id).collect()
    }

    pub(super) fn waits_for_proofs(&mut self, were_at_work: &[SessionId], cx: &mut Context<Self>) {
        for &id in were_at_work {
            let has_rested = self.state.session(id).is_some_and(|session| {
                let may_be_done = matches!(
                    session.agent_status,
                    AgentStatus::Idle | AgentStatus::ReadyForReview
                );
                may_be_done && !is_at_work(session)
            });
            if !has_rested {
                continue;
            }
            let gives_up = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PROOF_WAIT).await;
                this.update(cx, |this, cx| {
                    this.settling.0.remove(&id);
                    cx.notify();
                })
                .ok();
            });
            self.settling.0.insert(id, gives_up);
        }
    }

    pub(crate) fn is_waiting_for_a_proof(&self, session: &TaskSession) -> bool {
        self.settling.0.contains_key(&session.id) && self.proof_of(session).is_none()
    }
}
