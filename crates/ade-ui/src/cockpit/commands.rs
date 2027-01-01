use std::sync::Arc;

use ade_bridge::Installer;
use ade_core::{
    AgentKind, AgentStatus, BusEvent, BusRecv, Cause, Line, Project, ProjectId, SessionChange,
    SessionId, TaskSession, Trouble, reordered,
};
use ade_words::Told;
use gpui_kit::{App, Context, Entity, Focusable as _, Window};

use super::{CenterView, Choices, Cockpit, PanelTab};
use crate::demo;
use crate::editor::page::leaving;
use crate::terminals::{Preset, Terminals, TerminalsEvent};

pub(super) use ade_core::UNTITLED as NEW_SESSION_TITLE;

pub fn nothing_was_said(session: &TaskSession) -> bool {
    let never_ran = session
        .trouble
        .as_ref()
        .is_some_and(|trouble| trouble.cause == Cause::NotStarted);
    session.agent == AgentKind::Claude
        && session.prompt.is_empty()
        && (never_ran || session.title == NEW_SESSION_TITLE || session.titled_by_its_task)
}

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

    pub(super) fn change(&mut self, id: SessionId, change: &SessionChange, cx: &mut Context<Self>) {
        let known = self.state.session(id);
        let Some(session) = known.and_then(|known| change.on(known)) else {
            return;
        };
        let session = BusEvent::Session(Arc::new(session));
        let host = self.pen.as_ref().filter(|pen| pen.is_at_the_host());
        let Some(bus) = self.bus.as_ref().filter(|_| host.is_some()) else {
            return self.dispatch(session, cx);
        };
        bus.publish(BusEvent::Change(id, Arc::new(change.clone())));
        self.receive(vec![BusRecv::Event(session)], cx);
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
        self.removes_with(self.hooks.clone(), id, cx);
    }

    pub fn remove_project_and_its_unmarked_line(&mut self, id: ProjectId, cx: &mut Context<Self>) {
        let hooks = self.hooks.clone();
        self.removes_with(hooks.map(Installer::also_takes_unmarked_lines), id, cx);
    }

    fn removes_with(&mut self, hooks: Option<Installer>, id: ProjectId, cx: &mut Context<Self>) {
        let Some(root) = self.state.project(id).map(|project| project.root.clone()) else {
            return;
        };
        self.dispatch(BusEvent::ProjectRemoved(id), cx);
        drop(leaving::servers_leave(&root, cx));
        self.drop_hooks(root, hooks, cx);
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
        self.start_with(project, choices, None, window, cx)
    }

    pub fn start_with(
        &mut self,
        project: ProjectId,
        choices: Choices,
        task: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SessionId> {
        let project = Arc::clone(self.state.project(project)?);
        let id = self.takes_the_place_to_come(project.id);
        let mut session = TaskSession::new(NEW_SESSION_TITLE, "", project.root.clone())
            .with_id(id)
            .with_project(project.id);
        if let Some(task) = &task {
            session.waits_with(task);
        }
        let id = self.launch(choices.apply(session), true, window, cx);
        if let Some(task) = task {
            self.say_first(id, task, cx);
        }
        Some(id)
    }

    pub(super) fn launch(
        &mut self,
        mut session: TaskSession,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> SessionId {
        if session.agent == AgentKind::Acp {
            return self.launch_a_guest(session, front, cx);
        }
        session.does(Told::RunningInTheTerminal);
        let id = session.id;
        if let Some(others) = self.strangers_it_begins_with(id) {
            session.strangers.get_or_insert_default().meet(&others);
        }
        self.loaded.insert(id);
        self.terminals.update(cx, |terminals, cx| {
            if session.slot.is_some() {
                terminals.share_caches(id);
            }
            terminals.open_agent(&session, front, window, cx);
        });
        let lives_in_a_terminal = session.agent != AgentKind::Claude;
        if front && !lives_in_a_terminal {
            self.links.begun = Some(id);
        }
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
        if front {
            self.turns_to(id);
            self.terminal_maximized = false;
            self.view = CenterView::Session;
            self.look_for_a_terminal(cx);
            if lives_in_a_terminal {
                self.turn_the_panel_to(PanelTab::Terminal);
                self.reveal_panel(cx);
            }
        }
        self.follow_git(&[], cx);
        cx.notify();
        id
    }

    pub fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if demo::refuses(window, cx) {
            return;
        }
        let Some(session) = self.selected.filter(|_| self.view == CenterView::Session) else {
            return;
        };
        if self.panel_in_view() && self.panel_tab() == PanelTab::Terminal {
            self.hide_panel(cx);
        } else {
            self.turn_the_panel_to(PanelTab::Terminal);
            self.reveal_panel(cx);
            self.stand_a_terminal(session, window, cx);
            self.types_in_the_terminal(session, window, cx);
        }
        cx.notify();
    }

    pub fn pick_panel(&mut self, tab: PanelTab, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.panel_session_in_sight();
        match session {
            Some(session) => self.show_panel_of(session, tab, cx),
            None => self.show_panel(tab, cx),
        }
        if let Some(session) = session.filter(|_| tab == PanelTab::Terminal) {
            self.stand_a_terminal(session, window, cx);
        }
    }

    pub(crate) fn open_terminal_of(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_panel_of(session, PanelTab::Terminal, cx);
        self.stand_a_terminal(session, window, cx);
        self.types_in_the_terminal(session, window, cx);
    }

    pub(crate) fn new_terminal_of(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(known) = self.state.session(session) else {
            return;
        };
        self.terminals.update(cx, |terminals, cx| {
            terminals.open_preset(known, Preset::Shell, window, cx);
        });
        self.show_panel_of(session, PanelTab::Terminal, cx);
        self.types_in_the_terminal(session, window, cx);
    }

    fn stand_a_terminal(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.state.session(session) else {
            return;
        };
        self.terminals.update(cx, |terminals, cx| {
            if terminals.active(session.id).is_none() {
                terminals.open_preset(session, Preset::Shell, window, cx);
            }
        });
    }

    pub fn new_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if demo::refuses(window, cx) {
            return;
        }
        let Some(session) = self
            .selected_session()
            .filter(|_| self.view == CenterView::Session)
        else {
            return;
        };
        self.terminals.update(cx, |terminals, cx| {
            terminals.open_preset(session, Preset::Shell, window, cx);
        });
        self.turn_the_panel_to(PanelTab::Terminal);
        self.reveal_panel(cx);
        cx.notify();
    }

    pub fn open_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.selected.filter(|_| self.view == CenterView::Session) else {
            return;
        };
        self.turn_the_panel_to(PanelTab::Terminal);
        self.reveal_panel(cx);
        self.terminal_maximized = true;
        self.types_in_the_terminal(session, window, cx);
        cx.notify();
    }

    pub fn types_in_a_terminal(&self, window: &Window, cx: &App) -> bool {
        self.shown_session()
            .and_then(|session| self.terminals.read(cx).active(session))
            .is_some_and(|tab| tab.view.focus_handle(cx).is_focused(window))
    }

    pub fn toggle_terminal_maximized(&mut self, cx: &mut Context<Self>) {
        if self.terminal_maximized() {
            self.show_chat(cx);
        } else {
            self.terminal_maximized = true;
            cx.notify();
        }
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
                let cut = self.trouble_of_a_turn(session);
                let note = Told::RunningInTheTerminal;
                self.settle_with(session, AgentStatus::Idle, note, cut, cx);
            }
            TerminalsEvent::AgentFound(_) => cx.notify(),
            TerminalsEvent::AgentPrinted(session) => self.agent_printed(session, cx),
            TerminalsEvent::AgentMoved(session) => self.look_for_a_question(session, cx),
            TerminalsEvent::AgentTypedTo(session) => self.look_after_a_key(session, cx),
            TerminalsEvent::AgentExited { session, .. } if self.starts_again(session, cx) => {}
            TerminalsEvent::AgentExited { session, code } => {
                self.agent_exited(session, code, cx);
                self.release_device(session, cx);
            }
            TerminalsEvent::AgentFailed(session) => self.agent_failed(session, cx),
            TerminalsEvent::AgentClosed(session) => self.release_device(session, cx),
            TerminalsEvent::NotTyped(session, bytes) => self.was_not_typed(session, bytes, cx),
        }
    }

    pub(super) fn settle(
        &mut self,
        id: SessionId,
        status: AgentStatus,
        note: impl Into<Line>,
        cx: &mut Context<Self>,
    ) {
        let known = self
            .state
            .session(id)
            .and_then(|session| session.trouble.clone());
        self.settle_with(id, status, note, known, cx);
    }

    pub(super) fn trouble_of_a_turn(&self, id: SessionId) -> Option<Trouble> {
        self.state
            .session(id)
            .and_then(|session| session.trouble.clone())
            .filter(|trouble| !trouble.cause.ended_the_agent())
    }

    pub(super) fn settle_with(
        &mut self,
        id: SessionId,
        status: AgentStatus,
        note: impl Into<Line>,
        trouble: Option<Trouble>,
        cx: &mut Context<Self>,
    ) {
        let settled = SessionChange::Settled {
            status,
            note: note.into(),
            trouble,
        };
        self.change(id, &settled, cx);
    }
}
