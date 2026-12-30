use ade_core::{ProjectId, SessionId};
use ade_project::{ProjectError, Run, on_port};
use ade_words as say;
use gpui_kit::{App, Context, Window};

use super::{Cockpit, PanelTab, ProjectSetup};
use crate::demo;
use crate::fault::Fault;
use crate::terminals::{RUN_TAB, SETUP_TAB};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunState {
    NoCommand,
    Unreviewed,
    Idle(String),
    Running(String),
}

impl RunState {
    pub fn command(&self) -> Option<&str> {
        match self {
            RunState::NoCommand | RunState::Unreviewed => None,
            RunState::Idle(command) | RunState::Running(command) => Some(command),
        }
    }
}

impl ProjectSetup {
    pub fn run_reviewed(&self) -> bool {
        let configured = self.config.run.commands();
        configured == [None, None]
            || self
                .approved_run
                .as_ref()
                .is_some_and(|approved| approved.commands() == configured)
    }
}

impl Cockpit {
    pub(super) fn setup_of(&self, session: SessionId) -> Option<&ProjectSetup> {
        let project = self.state.session(session)?.project_id?;
        self.setup(project).map(|setup| &**setup)
    }

    pub(super) fn reviewed_run(&self, session: SessionId) -> Option<&Run> {
        let setup = self.setup_of(session)?;
        setup.approved_run.as_ref().filter(|_| setup.run_reviewed())
    }

    pub fn preview_address(&self, session: SessionId) -> Option<String> {
        let said = self.servers.stands_at(session).map(str::to_owned);
        said.or_else(|| self.planned_address(session))
    }

    pub(super) fn planned_address(&self, session: SessionId) -> Option<String> {
        let planned = self.setup_of(session)?.config.run.preview.as_deref()?;
        if self.copy_of(session).is_none() || on_port(planned, 0).is_none() {
            return Some(planned.to_owned());
        }
        on_port(planned, self.port_of(session)?.first)
    }

    pub fn project_setup_command(&self, project: ProjectId) -> Option<&str> {
        let setup = self.setup(project)?;
        setup
            .approved_run
            .as_ref()
            .filter(|_| setup.run_reviewed())?
            .setup
            .as_deref()
    }

    pub fn setup_command(&self, session: SessionId) -> Option<&str> {
        self.reviewed_run(session)?.setup.as_deref()
    }

    pub fn run_state(&self, session: SessionId, cx: &App) -> RunState {
        let Some(setup) = self.setup_of(session) else {
            return RunState::NoCommand;
        };
        let aimed = self.aimed_run(session, cx);
        if setup.config.run.dev.is_none() && aimed.is_none() {
            return RunState::NoCommand;
        }
        let usual = || self.reviewed_run(session).and_then(|run| run.dev.clone());
        let Some(command) = aimed.or_else(usual) else {
            return RunState::Unreviewed;
        };
        let terminals = self.terminals.read(cx);
        if self.is_asking_for_its_port(session) || terminals.is_running_named(session, RUN_TAB, cx)
        {
            RunState::Running(command)
        } else {
            RunState::Idle(command)
        }
    }

    pub(super) fn run_named(
        &mut self,
        session: SessionId,
        name: &'static str,
        line: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some(line), Some(folder)) = (
            line,
            self.state
                .session(session)
                .map(|session| session.project_root.clone()),
        ) else {
            return false;
        };
        self.terminals.update(cx, |terminals, cx| {
            terminals.run_line(session, &folder, name, &line, window, cx);
        });
        true
    }

    pub(crate) fn fault_of_the_run_on_a_device(&self, id: SessionId, cx: &App) -> Option<Fault> {
        self.chosen_device(id, cx)?;
        let view = self.terminals.read(cx).named(id, RUN_TAB)?.view.read(cx);
        let ended = view.has_ended() && !view.went_well();
        ended.then(|| self.fault_of_the_app_in(id, cx)).flatten()
    }

    pub fn run_dev(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.run_state(session, cx).command().is_none() {
            return false;
        }
        let goes_to_the_device = self.aimed_run(session, cx).is_some();
        if goes_to_the_device && self.brings_it_before_the_run(session, window, cx) {
            self.show_panel_of(session, PanelTab::Preview, cx);
            return true;
        }
        self.runs_now(session, window, cx)
    }

    pub(super) fn runs_now(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(line) = self.run_state(session, cx).command().map(str::to_owned) else {
            return false;
        };
        if !self.runs_on_its_port(session, &line, window, cx)
            && !self.run_named(session, RUN_TAB, Some(line), window, cx)
        {
            return false;
        }
        self.starts_anew(session);
        self.watch_for_saves(session, cx);
        self.show_panel_of(session, PanelTab::Preview, cx);
        true
    }

    pub fn run_setup(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.start_setup(session, window, cx) {
            return false;
        }
        self.turn_the_panel_to(PanelTab::Terminal);
        self.reveal_panel_of(session, cx);
        cx.notify();
        true
    }

    pub(super) fn start_setup(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let line = self.setup_command(session).map(str::to_owned);
        if !self.run_named(session, SETUP_TAB, line, window, cx) {
            return false;
        }
        let shown = self
            .terminals
            .read(cx)
            .named(session, SETUP_TAB)
            .map(|tab| tab.id);
        if let Some(tab) = shown {
            self.terminals
                .update(cx, |terminals, cx| terminals.select(session, tab, cx));
        }
        cx.notify();
        true
    }

    pub fn run_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if demo::refuses(window, cx) {
            return;
        }
        if let Some(session) = self.shown_session() {
            self.run_project_of(session, window, cx);
        }
    }

    pub(crate) fn run_project_of(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.run_state(session, cx) {
            RunState::NoCommand => self.offer_run(session, cx),
            RunState::Unreviewed => self.open_session_project(session, cx),
            RunState::Idle(_) => {
                self.run_dev(session, window, cx);
            }
            RunState::Running(_) => self.show_panel_of(session, PanelTab::Preview, cx),
        }
    }

    pub fn stop_project(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.shown_session() else {
            return;
        };
        if matches!(self.run_state(session, cx), RunState::Running(_)) {
            self.stop_dev(session, cx);
        }
    }

    pub fn stop_dev(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.needs_no_port(session);
        self.terminals.update(cx, |terminals, cx| {
            terminals.stop_named(session, RUN_TAB, cx)
        });
        cx.notify();
    }

    pub fn save_run(&mut self, project: ProjectId, run: Run, cx: &mut Context<Self>) {
        let reviewed = self
            .setup(project)
            .is_some_and(|setup| setup.run_reviewed());
        self.change_setup(
            project,
            move |place| {
                let mut config = place.config()?;
                config.run = run;
                place.saves(&config)?;
                if reviewed {
                    place.approvals()?.approve_run(place.project, &config.run)?;
                }
                Ok(())
            },
            cx,
        );
    }

    pub fn approve_run(&mut self, project: ProjectId, seen: Run, cx: &mut Context<Self>) {
        self.change_setup(
            project,
            move |place| {
                if place.config()?.run.commands() != seen.commands() {
                    return Err(ProjectError::Invalid(
                        say::cockpit::run_commands_in_ade().to_owned(),
                    ));
                }
                place.approvals()?.approve_run(place.project, &seen)
            },
            cx,
        );
    }

    pub fn open_session_project(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let project = self
            .state
            .session(session)
            .and_then(|session| session.project_id);
        if let Some(project) = project {
            self.open_project(project, cx);
        }
    }
}
