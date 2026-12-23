use std::path::Path;

use ade_core::{SessionId, Surface};
use gpui_kit::{App, Context, Window};

use super::frame::Lead;
use super::{CenterView, Cockpit, PanelTab};

#[derive(Clone, Copy, Debug)]
pub(super) struct Lent {
    session: SessionId,
    tab: PanelTab,
    hidden: bool,
    lead: Lead,
}

impl Cockpit {
    pub fn terminal_maximized(&self) -> bool {
        self.terminal_maximized
            && !self.panel_collapsed
            && self.panel_tab == PanelTab::Terminal
            && self.view == CenterView::Session
    }

    pub fn panel_tab(&self) -> PanelTab {
        match self.panel_tab {
            PanelTab::Team if self.team().is_none() => PanelTab::Changes,
            tab => tab,
        }
    }

    pub fn active_surface(&self) -> Option<Surface> {
        let project = self.selected_project()?;
        let devices = self
            .selected
            .map(|id| self.device_surfaces(id))
            .unwrap_or_default();
        [self.surface_of_the_agent(), self.surface]
            .into_iter()
            .flatten()
            .find(|surface| project.has_surface(*surface) || devices.contains(surface))
            .or_else(|| project.surfaces.first().copied())
            .or_else(|| devices.first().copied())
    }

    pub fn show_panel(&mut self, tab: PanelTab, cx: &mut Context<Self>) {
        self.turn_from_commit();
        self.panel_tab = tab;
        self.reveal_panel();
        if tab != PanelTab::Terminal {
            self.terminal_maximized = false;
        }
        cx.notify();
    }

    pub fn show_chat(&mut self, cx: &mut Context<Self>) {
        if self.terminal_maximized() {
            self.terminal_maximized = false;
            cx.notify();
        }
    }

    pub fn show_surface(&mut self, surface: Surface, cx: &mut Context<Self>) {
        self.surface = Some(surface);
        self.stay_on(surface);
        cx.notify();
    }

    pub fn panel_to_keep(&self) -> (bool, bool) {
        let lent = self.frame.lent.as_ref();
        let hidden = lent.map_or(self.panel_collapsed, |lent| lent.hidden);
        (hidden, self.frame.panel_waits)
    }

    pub fn let_the_panel_wait_for_work(&mut self, waits: bool) {
        self.frame.panel_waits = waits && self.panel_collapsed;
    }

    pub(super) fn show_the_first_work(&mut self, cx: &mut Context<Self>) {
        let is_there = self
            .shown_session()
            .is_some_and(|session| self.sharing.has_changed_files(session));
        if !self.frame.panel_waits || !is_there {
            return;
        }
        if self.panel_in_view() {
            self.frame.panel_waits = self.frame.lent.is_some();
        } else if self.panel_collapsed && self.has_room_for_the_panel() {
            self.show_panel(PanelTab::Changes, cx);
        }
    }

    pub(super) fn files_were_added(&mut self, root: &Path, cx: &mut Context<Self>) {
        let working = self
            .selected_session()
            .filter(|session| session.project_root == root && session.main_agent_works())
            .map(|session| session.id);
        if let Some(session) = working {
            self.sharing.note_changed_files(session);
            self.show_the_first_work(cx);
        }
    }

    pub(super) fn agents_tab_is_open(&self, session: SessionId, cx: &App) -> bool {
        let terminals = self.terminals.read(cx);
        terminals.active(session).is_some_and(|tab| tab.agent)
    }

    pub fn answer_in_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown_session() else {
            return;
        };
        let lent = self.lent_to(session);
        self.show_agent_terminal(window, cx);
        self.frame.lent = lent;
        self.links.answering = Some(session);
    }

    fn lent_to(&self, session: SessionId) -> Option<Lent> {
        if self.panel_in_view() && self.panel_tab == PanelTab::Terminal {
            return self.frame.lent.map(|lent| Lent { session, ..lent });
        }
        Some(Lent {
            session,
            tab: self.panel_tab,
            hidden: self.panel_collapsed,
            lead: self.frame.lead,
        })
    }

    pub fn give_the_panel_back(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.shown_session() != Some(session) {
            return;
        }
        let lent = self.frame.lent.take_if(|lent| lent.session == session);
        let Some(lent) = lent.filter(|_| self.agents_tab_is_open(session, cx)) else {
            return;
        };
        self.panel_tab = lent.tab;
        self.panel_collapsed = lent.hidden;
        self.terminal_maximized = false;
        self.frame.lead = lent.lead;
        self.show_the_first_work(cx);
        cx.notify();
    }
}
