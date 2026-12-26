use std::sync::Arc;

use ade_core::{AgentKind, Project, SessionId, TaskSession, title_of};
use gpui_kit::Entity;

use super::{Availability, CenterView, Cockpit, CockpitState};
use crate::signal::{Lines, Turns};
use crate::terminals::Terminals;

impl Cockpit {
    pub fn terminals(&self) -> &Entity<Terminals> {
        &self.terminals
    }

    pub fn availability(&self, agent: AgentKind) -> Availability {
        match agent {
            AgentKind::Claude => self.claude_availability(),
            AgentKind::Codex => self.codex,
            AgentKind::Shell | AgentKind::Acp => Availability::Found,
        }
    }

    pub fn state(&self) -> &CockpitState {
        &self.state
    }

    pub fn view(&self) -> CenterView {
        self.view
    }

    pub fn selected(&self) -> Option<SessionId> {
        self.selected
    }

    pub fn selected_session(&self) -> Option<&Arc<TaskSession>> {
        self.selected.and_then(|id| self.state.session(id))
    }

    pub fn selected_project(&self) -> Option<&Arc<Project>> {
        self.selected_session()
            .and_then(|session| self.state.project_of(session))
    }

    pub(crate) fn last_request(&self, session: &TaskSession) -> Option<String> {
        let timeline = self.state.timeline(session.id)?;
        let asked = self.turns.last_request(session.id, timeline)?;
        let is_the_name = title_of(&asked).as_deref() == Some(&*session.title);
        (!is_the_name).then_some(asked)
    }

    pub(crate) fn has_edited(&self, session: &TaskSession) -> Option<bool> {
        let timeline = self.state.timeline(session.id);
        let timeline = timeline.filter(|_| session.talks_in_the_chat())?;
        Some(self.turns.has_edited(session.id, timeline))
    }

    pub(crate) fn turns(&self) -> &Turns {
        &self.turns
    }

    pub(crate) fn lines(&self) -> &Lines {
        &self.lines
    }

    pub fn skipped_events(&self) -> u64 {
        self.skipped
    }
}
