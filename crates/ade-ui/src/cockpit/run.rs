use ade_core::SessionId;
use gpui_kit::{App, Context, Window};

use super::{CenterView, Cockpit, PanelTab};
use crate::terminals::{RUN_TAB, SETUP_TAB};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunState {
    NoCommand,
    Idle(String),
    Running(String),
}

impl RunState {
    pub fn command(&self) -> Option<&str> {
        match self {
            RunState::NoCommand => None,
            RunState::Idle(command) | RunState::Running(command) => Some(command),
        }
    }
}

impl Cockpit {
    fn run_config(&self, session: SessionId) -> Option<&ade_project::Run> {
        let project = self.state.session(session)?.project_id?;
        Some(&self.setup(project)?.config.run)
    }

    pub fn preview_address(&self, session: SessionId) -> Option<&str> {
        self.run_config(session)?.preview.as_deref()
    }

    pub fn setup_command(&self, session: SessionId) -> Option<&str> {
        self.run_config(session)?.setup.as_deref()
    }

    pub fn run_state(&self, session: SessionId, cx: &App) -> RunState {
        let Some(command) = self.run_config(session).and_then(|run| run.dev.clone()) else {
            return RunState::NoCommand;
        };
        if self
            .terminals
            .read(cx)
            .is_running_named(session, RUN_TAB, cx)
        {
            RunState::Running(command)
        } else {
            RunState::Idle(command)
        }
    }

    fn run_named(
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

    pub fn run_dev(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let line = self.run_state(session, cx).command().map(str::to_owned);
        if !self.run_named(session, RUN_TAB, line, window, cx) {
            return false;
        }
        self.panel_tab = PanelTab::Preview;
        self.panel_collapsed = false;
        cx.notify();
        true
    }

    pub fn run_setup(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let line = self.setup_command(session).map(str::to_owned);
        if !self.run_named(session, SETUP_TAB, line, window, cx) {
            return false;
        }
        self.panel_tab = PanelTab::Terminal;
        self.panel_collapsed = false;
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

    pub fn stop_dev(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.terminals.update(cx, |terminals, cx| {
            terminals.stop_named(session, RUN_TAB, cx)
        });
        cx.notify();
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

    pub fn shows_project(&self) -> bool {
        matches!(self.view, CenterView::Project(_))
    }
}
