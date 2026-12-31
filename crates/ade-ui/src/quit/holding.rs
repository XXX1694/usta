use ade_core::{AgentKind, AgentStatus, SessionId, TaskSession};
use gpui_kit::{App, Entity};

use super::{Why, apart, unsaved};
use crate::cockpit::Cockpit;
use crate::editor::page::leaving;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holding {
    pub agents: usize,
    pub resting: usize,
    pub terminals: usize,
    pub is_unknown: bool,
    pub scenarios: usize,
    pub git: bool,
    pub queued: usize,
    pub unsaved: usize,
    pub files: usize,
}

impl Holding {
    pub fn by(cockpit: &Entity<Cockpit>, cx: &App) -> Self {
        let counted = Counted::of(cockpit, Why::Restart, cx);
        let view = cockpit.read(cx);
        let agents = counted.working + counted.left_running;
        Self {
            agents,
            resting: counted.resting,
            terminals: counted.running.saturating_sub(agents),
            is_unknown: apart::living_unseen(cockpit, cx).is_none(),
            scenarios: view.desk().read(cx).scenarios_going().len(),
            git: !view.git_at_work().is_empty(),
            queued: match view.store() {
                Some(_) => 0,
                None => view.queued_messages(),
            },
            unsaved: unsaved(cx),
            files: leaving::would_be_lost(cx).len(),
        }
    }

    pub fn is_nothing(&self) -> bool {
        *self == Self::default()
    }

    pub fn is_ready_to_restart(&self) -> bool {
        Self {
            resting: 0,
            ..*self
        } == Self::default()
    }

    pub fn is_only_git(&self) -> bool {
        let only_git = Self {
            git: true,
            ..Self::default()
        };
        *self == only_git
    }
}

pub(super) struct Counted {
    pub(super) working: usize,
    pub(super) left_running: usize,
    pub(super) resting: usize,
    pub(super) running: usize,
}

impl Counted {
    pub(super) fn of(cockpit: &Entity<Cockpit>, why: Why, cx: &App) -> Self {
        let view = cockpit.read(cx);
        let terminals = view.terminals().read(cx);
        let queue = view.state().queue();
        let is_the_mac = why != Why::Asked;
        let has_its_agent =
            |id: SessionId| view.has_a_guest(id) || terminals.running_agent(id, cx).is_some();
        let is_at_work = |session: &TaskSession| match session.agent_status {
            AgentStatus::Working => true,
            AgentStatus::NeedsYou => is_the_mac,
            _ => queue.has_at_work(session.id),
        };
        let left_a_command =
            |session: &TaskSession| session.commands_left_running > 0 && has_its_agent(session.id);
        let is_there = |id: SessionId| {
            let is_seen = terminals.running_in(id, cx) > 0;
            is_seen || view.has_a_guest(id) || queue.has_at_work(id)
        };
        let counts = |is_meant: &dyn Fn(&TaskSession) -> bool| {
            let sessions = view.state().sessions().iter();
            sessions
                .filter(|session| is_there(session.id) && is_meant(session))
                .count()
        };
        let resting = counts(&|session| {
            is_the_mac
                && session.agent == AgentKind::Claude
                && has_its_agent(session.id)
                && !is_at_work(session)
                && !left_a_command(session)
        });
        let guests = counts(&|session| {
            let would_be_stopped = is_at_work(session) || left_a_command(session);
            view.has_a_guest(session.id) && would_be_stopped
        });
        let unopened = counts(&|session| {
            let is_unopened = terminals.running_in(session.id, cx) == 0;
            is_unopened && queue.has_at_work(session.id) && is_at_work(session)
        });
        let seen = terminals.running(cx).saturating_sub(resting) + guests + unopened;
        let unseen = apart::living_unseen(cockpit, cx).unwrap_or(0);
        Self {
            working: counts(&is_at_work),
            left_running: counts(&|session| !is_at_work(session) && left_a_command(session)),
            resting,
            running: seen.max(unseen),
        }
    }
}
