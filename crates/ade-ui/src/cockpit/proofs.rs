use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, Evidence, Proof, SessionId, TaskSession, TimelineItem,
};
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, PanelTab};

#[derive(Default)]
pub(super) struct Proofs(HashMap<SessionId, Arc<Proof>>);

impl Cockpit {
    pub fn proof_of(&self, session: &TaskSession) -> Option<&Arc<Proof>> {
        let proof = self.proofs.0.get(&session.id)?;
        let is_busy = matches!(
            session.agent_status,
            AgentStatus::Working | AgentStatus::NeedsYou
        );
        let timeline = self.state.timeline(session.id);
        let mut items = timeline
            .into_iter()
            .flat_map(|told| told.items().iter().rev());
        let asked = items.find_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event.started_at),
            _ => None,
        });
        let is_of_this_turn = asked.is_none_or(|asked| asked <= proof.began_at);
        (is_of_this_turn && !is_busy).then_some(proof)
    }

    pub fn evidence_of(&self, session: &TaskSession) -> Option<Evidence> {
        self.proof_of(session)?.evidence()
    }

    pub(crate) fn tells_the_proof_beside(&self, session: &TaskSession) -> bool {
        let reads_changes = self.panel_shown() && self.panel_tab() == PanelTab::Changes;
        reads_changes && self.git_of(session).is_some()
    }

    pub(super) fn hear_proofs(&mut self, batch: &[BusRecv]) {
        for message in batch {
            match message {
                BusRecv::Event(BusEvent::Proof(proof)) => {
                    self.proofs.0.insert(proof.session_id, Arc::clone(proof));
                }
                BusRecv::Event(BusEvent::SessionDeleted(id)) => {
                    self.proofs.0.remove(id);
                }
                _ => {}
            }
        }
    }

    pub(super) fn read_the_proof(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let (Some(home), Some(session)) = (self.home(), self.state.session(id)) else {
            return;
        };
        let folder = session.project_root.clone();
        let files = self.git_of(session).map(|git| {
            let files = git.files.iter();
            files.map(|file| file.path.clone()).collect::<Vec<_>>()
        });
        let files = files.unwrap_or_default();
        let read = cx.background_spawn(async move {
            ade_bridge::latest_proof(&home, id, &folder, &files).map(Arc::new)
        });
        cx.spawn(async move |this, cx| {
            let Some(proof) = read.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if this.proofs.0.get(&id) != Some(&proof) {
                    this.proofs.0.insert(id, proof);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
