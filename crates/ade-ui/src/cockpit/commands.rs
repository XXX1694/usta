use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, GateStatus, Project, ProjectId, SessionId, TaskSession,
    reordered,
};
use gpui_kit::{App, AppContext as _, Context, Entity, Focusable as _, Task, Window};

use super::{CenterView, Choices, Cockpit, PanelTab};
use crate::terminals::{CliVersion, Preset, Terminals, TerminalsEvent};

pub(super) const NEW_SESSION_TITLE: &str = "New session";
const IN_TERMINAL: &str = "Running in the Terminal tab";
const EXITED: &str = "The agent exited";
const STOPPED: &str = "The agent was stopped by a signal";
const NOT_STARTED: &str = "The agent did not start";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Availability {
    #[default]
    Unknown,
    Found,
    Missing,
}

impl From<bool> for Availability {
    fn from(found: bool) -> Self {
        if found {
            Availability::Found
        } else {
            Availability::Missing
        }
    }
}

impl Cockpit {
    pub(super) fn dispatch(&mut self, event: BusEvent, cx: &mut Context<Self>) {
        if let Some(bus) = &self.bus {
            bus.publish(event.clone());
        }
        self.receive(vec![BusRecv::Event(event)], cx);
    }

    pub fn probe_agents(&mut self, cx: &mut Context<Self>) {
        self._probe = Some([self.look_for_agents(cx), self.ask_claude_version(cx)]);
    }

    fn look_for_agents(&self, cx: &mut Context<Self>) -> Task<()> {
        let shell = self.terminals.read(cx).shell().to_owned();
        let probe = cx
            .background_spawn(async move { ade_terminal::installed(&shell, &["claude", "codex"]) });
        cx.spawn(async move |this, cx| {
            let found = match probe.await {
                Ok(found) => found,
                Err(error) => {
                    tracing::warn!(%error, "could not ask the login shell for the agents");
                    return;
                }
            };
            this.update(cx, |this, cx| {
                this.claude = found.first().copied().unwrap_or(false).into();
                this.codex = found.get(1).copied().unwrap_or(false).into();
                cx.notify();
            })
            .ok();
        })
    }

    fn ask_claude_version(&self, cx: &mut Context<Self>) -> Task<()> {
        let shell = self.terminals.read(cx).shell().to_owned();
        let terminals = self.terminals.downgrade();
        let probe = cx.background_spawn(async move { ade_terminal::version(&shell, "claude") });
        cx.spawn(async move |_, cx| {
            let version = match probe.await {
                Ok(told) => told.as_deref().and_then(CliVersion::parse),
                Err(error) => {
                    tracing::warn!(%error, "could not ask Claude Code for its version");
                    return;
                }
            };
            terminals
                .update(cx, |terminals, _| terminals.use_claude_version(version))
                .ok();
        })
    }

    pub fn register_project(&mut self, project: Project, cx: &mut Context<Self>) -> ProjectId {
        if let Some(known) = self.state.project_at(&project.root) {
            return known.id;
        }
        let position = self
            .state
            .projects()
            .iter()
            .map(|known| known.position + 1)
            .max()
            .unwrap_or(0);
        let project = project.with_position(position);
        let id = project.id;
        self.reviewed.insert(id);
        self.dispatch(BusEvent::Project(Arc::new(project)), cx);
        self.install_hooks(id, cx);
        id
    }

    pub fn remove_project(&mut self, id: ProjectId, cx: &mut Context<Self>) {
        let Some(root) = self.state.project(id).map(|project| project.root.clone()) else {
            return;
        };
        self.dispatch(BusEvent::ProjectRemoved(id), cx);
        self.drop_hooks(root, cx);
    }

    pub fn move_project(&mut self, id: ProjectId, to: usize, cx: &mut Context<Self>) {
        let projects: Vec<Project> = self
            .state
            .projects()
            .iter()
            .map(|project| Project::clone(project))
            .collect();
        for changed in reordered(&projects, id, to) {
            self.dispatch(BusEvent::Project(Arc::new(changed)), cx);
        }
    }

    pub fn start_session(
        &mut self,
        project: ProjectId,
        choices: Choices,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SessionId> {
        let project = Arc::clone(self.state.project(project)?);
        let session =
            TaskSession::new(NEW_SESSION_TITLE, "", project.root.clone()).with_project(project.id);
        Some(self.launch(choices.apply(session), true, window, cx))
    }

    pub(super) fn launch(
        &mut self,
        mut session: TaskSession,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SessionId {
        session.activity = Some(IN_TERMINAL.to_owned());
        let id = session.id;
        self.loaded.insert(id);
        self.terminals.update(cx, |terminals, cx| {
            if session.slot.is_some() {
                terminals.share_caches(id);
            }
            terminals.open_agent(&session, front, window, cx);
        });
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
        if front {
            self.selected = Some(id);
            self.terminal_maximized = false;
            self.view = CenterView::Session;
            self.panel_tab = PanelTab::Terminal;
            self.reveal_panel();
        }
        self.follow_git(&[], cx);
        cx.notify();
        id
    }

    pub fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.selected.filter(|_| self.view == CenterView::Session) else {
            return;
        };
        if self.panel_in_view() && self.panel_tab == PanelTab::Terminal {
            self.hide_panel();
        } else {
            self.panel_tab = PanelTab::Terminal;
            self.reveal_panel();
            self.terminals.update(cx, |terminals, cx| {
                terminals.focus_active(session, window, cx);
            });
        }
        cx.notify();
    }

    pub fn new_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self
            .selected_session()
            .filter(|_| self.view == CenterView::Session)
        else {
            return;
        };
        self.terminals.update(cx, |terminals, cx| {
            terminals.open_preset(session, Preset::Shell, window, cx);
        });
        self.panel_tab = PanelTab::Terminal;
        self.reveal_panel();
        cx.notify();
    }

    pub fn open_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.selected.filter(|_| self.view == CenterView::Session) else {
            return;
        };
        self.panel_tab = PanelTab::Terminal;
        self.reveal_panel();
        self.terminal_maximized = true;
        self.terminals.update(cx, |terminals, cx| {
            terminals.focus_active(session, window, cx);
        });
        cx.notify();
    }

    pub fn open_agent_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(session) = self.selected {
            self.terminals.update(cx, |terminals, cx| {
                if let Some(tab) = terminals.agent(session).map(|tab| tab.id) {
                    terminals.select(session, tab, cx);
                }
            });
        }
        self.open_terminal(window, cx);
    }

    pub fn types_in_a_terminal(&self, window: &Window, cx: &App) -> bool {
        self.shown_session()
            .and_then(|session| self.terminals.read(cx).active(session))
            .is_some_and(|tab| tab.view.focus_handle(cx).is_focused(window))
    }

    pub fn toggle_terminal_maximized(&mut self, cx: &mut Context<Self>) {
        self.terminal_maximized = !self.terminal_maximized;
        cx.notify();
    }

    pub(super) fn on_terminal_event(
        &mut self,
        _: Entity<Terminals>,
        event: &TerminalsEvent,
        cx: &mut Context<Self>,
    ) {
        match *event {
            TerminalsEvent::AgentStarted(session) => {
                self.agent_started(session, cx);
                self.settle(session, AgentStatus::Idle, IN_TERMINAL.to_owned(), cx);
            }
            TerminalsEvent::AgentExited { session, code } => {
                let (status, note) = match code {
                    Some(0) => (AgentStatus::Done, EXITED.to_owned()),
                    Some(code) => (AgentStatus::Failed, format!("{EXITED} with code {code}")),
                    None => (AgentStatus::Failed, STOPPED.to_owned()),
                };
                self.settle(session, status, note, cx);
                self.release_device(session, cx);
            }
            TerminalsEvent::AgentFailed(session) => {
                self.settle(session, AgentStatus::Failed, NOT_STARTED.to_owned(), cx);
            }
            TerminalsEvent::AgentClosed(session) => self.release_device(session, cx),
        }
    }

    pub(super) fn settle(
        &mut self,
        id: SessionId,
        status: AgentStatus,
        note: String,
        cx: &mut Context<Self>,
    ) {
        let Some(current) = self.state.session(id) else {
            return;
        };
        if current.agent_status == status && current.activity.as_deref() == Some(note.as_str()) {
            return;
        }
        let mut session = TaskSession::clone(current);
        session.agent_status = status;
        if status.is_ended() && session.gate_status == GateStatus::Running {
            session.gate_status = GateStatus::NotRun;
        }
        session.activity = Some(note);
        session.attention = None;
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }
}
