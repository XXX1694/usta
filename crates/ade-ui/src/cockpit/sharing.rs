use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, BusRecv, SessionId, TaskSession, TracePayload};
use gpui_kit::Context;

use super::Cockpit;
use crate::fault::{Fault, about_neighbour};

#[derive(Default)]
pub(super) struct Sharing {
    edits: HashMap<SessionId, HashSet<String>>,
    changed: HashSet<SessionId>,
    dismissed: HashSet<(SessionId, SessionId)>,
}

impl Sharing {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.edits.remove(&id);
        self.changed.remove(&id);
        self.dismissed
            .retain(|(viewer, other)| *viewer != id && *other != id);
    }

    pub(super) fn note_changed_files(&mut self, id: SessionId) {
        self.changed.insert(id);
    }

    pub(super) fn has_changed_files(&self, id: SessionId) -> bool {
        self.changed.contains(&id)
    }
}

fn works_there(session: &TaskSession) -> bool {
    session.is_active() && session.agent != AgentKind::Shell
}

impl Cockpit {
    pub(super) fn follow_edits(&mut self, batch: &[BusRecv]) {
        for message in batch {
            let BusRecv::Event(BusEvent::Trace(event)) = message else {
                continue;
            };
            if let TracePayload::FileEdit { path, .. } = &event.payload {
                self.sharing.note_changed_files(event.session_id);
                let edits = self.sharing.edits.entry(event.session_id).or_default();
                if !edits.contains(path) {
                    edits.insert(path.clone());
                }
            }
        }
    }

    pub fn agent_in(&self, project: ade_core::ProjectId) -> Option<&Arc<TaskSession>> {
        let root = &self.state.project(project)?.root;
        self.state
            .sessions()
            .iter()
            .filter(|session| works_there(session) && session.project_root == *root)
            .max_by_key(|session| session.updated_at)
    }

    pub fn neighbour_in_the_same_files(&self, id: SessionId) -> Option<(SessionId, &str)> {
        let session = self.state.session(id).filter(|known| works_there(known))?;
        let mine = self.sharing.edits.get(&id)?;
        self.state
            .sessions()
            .iter()
            .filter(|other| other.id != id && works_there(other))
            .filter(|other| other.project_root == session.project_root)
            .filter(|other| !self.sharing.dismissed.contains(&(id, other.id)))
            .find_map(|other| {
                let theirs = self.sharing.edits.get(&other.id)?;
                let both = mine.intersection(theirs).min()?;
                Some((other.id, both.as_str()))
            })
    }

    pub fn fault_of_sharing(&self, id: SessionId) -> Option<Fault> {
        let (other, path) = self.neighbour_in_the_same_files(id)?;
        let title = &self.state.session(other)?.title;
        Some(about_neighbour(title, path, other))
    }

    pub fn dismiss_sharing(&mut self, id: SessionId, cx: &mut Context<Self>) {
        while let Some((other, _)) = self.neighbour_in_the_same_files(id) {
            self.sharing.dismissed.insert((id, other));
        }
        cx.notify();
    }
}
