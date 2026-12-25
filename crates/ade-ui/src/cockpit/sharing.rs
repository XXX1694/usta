use std::collections::{HashMap, HashSet};
use std::path::Path;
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

    pub(super) fn has_edited(&self, id: SessionId, path: &Path) -> bool {
        let edits = self.edits.get(&id);
        edits.is_some_and(|edits| path.to_str().is_some_and(|path| edits.contains(path)))
    }

    pub(super) fn edited_by_both(
        &self,
        one: SessionId,
        other: SessionId,
    ) -> impl Iterator<Item = &str> {
        let both = self.edits.get(&one).zip(self.edits.get(&other));
        let shared = both
            .into_iter()
            .flat_map(|(one, other)| one.intersection(other));
        shared.map(String::as_str)
    }

    pub(super) fn has_changed_files(&self, id: SessionId) -> bool {
        self.changed.contains(&id)
    }
}

pub(super) fn works_there(session: &TaskSession) -> bool {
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
        let Some((other, path)) = self.neighbour_in_the_same_files(id) else {
            return self.fault_of_collision(id);
        };
        let title = &self.state.session(other)?.title;
        Some(about_neighbour(title, path, other))
    }

    pub fn dismiss_sharing(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.neighbour_in_the_same_files(id).is_none()
            && let Some(collision) = self.clash_of(id)
        {
            self.hides_collision(&collision, cx);
        }
        while let Some((other, _)) = self.neighbour_in_the_same_files(id) {
            self.sharing.dismissed.insert((id, other));
        }
        cx.notify();
    }
}
