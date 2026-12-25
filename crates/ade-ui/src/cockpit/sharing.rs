use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{AgentKind, BusEvent, BusRecv, SessionId, TaskSession, TracePayload};
use gpui_kit::Context;

use super::Cockpit;
use crate::crew::capitalized;
use crate::fault::{Fault, about_neighbour};

const AT_ONCE: Duration = Duration::from_secs(5);

struct Hand {
    session: SessionId,
    helper: Option<String>,
    at: Instant,
}

#[derive(Default)]
pub(super) struct Sharing {
    hands: HashMap<PathBuf, Hand>,
    edits: HashMap<SessionId, HashSet<String>>,
    changed: HashSet<SessionId>,
    dismissed: HashSet<(SessionId, SessionId)>,
}

impl Sharing {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.edits.remove(&id);
        self.hands.retain(|_, hand| hand.session != id);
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
    pub(super) fn follow_edits(&mut self, batch: &[BusRecv], at: Instant) {
        for message in batch {
            let BusRecv::Event(BusEvent::Trace(event)) = message else {
                continue;
            };
            if let TracePayload::FileEdit { path, .. } = &event.payload {
                self.sharing.note_changed_files(event.session_id);
                let hand = Hand {
                    session: event.session_id,
                    helper: event.agent_id.clone(),
                    at,
                };
                self.sharing.hands.insert(PathBuf::from(path), hand);
                let edits = self.sharing.edits.entry(event.session_id).or_default();
                if !edits.contains(path) {
                    edits.insert(path.clone());
                }
            }
        }
    }

    pub fn hand_in(&self, path: &Path, at: Instant) -> Option<String> {
        let hand = self.sharing.hands.get(path)?;
        let apart = hand.at.max(at) - hand.at.min(at);
        if apart > AT_ONCE {
            return None;
        }
        let helper = hand.helper.as_deref().and_then(|id| self.helper_named(id));
        let lead = self.state.session(hand.session)?.agent;
        Some(helper.unwrap_or_else(|| capitalized(lead.label())))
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
