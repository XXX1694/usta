use std::sync::Arc;

use ade_core::{SessionId, TaskSession, Team};
use gpui_kit::{Context, EventEmitter, Window};

use super::{Cockpit, PanelTab};

pub struct PanelWanted {
    pub types: Option<SessionId>,
}

impl EventEmitter<PanelWanted> for Cockpit {}

impl Cockpit {
    pub fn panel_is_apart(&self) -> bool {
        self.frame.panel_is_apart
    }

    pub fn panel_stands_apart(&mut self, apart: bool, cx: &mut Context<Self>) {
        self.frame.panel_is_apart = apart;
        self.frame.panel_stays_with = None;
        self.panel_collapsed = false;
        self.terminal_maximized = false;
        cx.notify();
    }

    pub fn panel_stays_with(&self) -> Option<SessionId> {
        let kept = self.frame.panel_stays_with;
        kept.filter(|id| self.frame.panel_is_apart && self.state.session(*id).is_some())
    }

    pub(crate) fn stay_to_keep(&self) -> Option<SessionId> {
        self.frame.panel_stays_with
    }

    pub fn panel_session(&self) -> Option<SessionId> {
        self.panel_stays_with().or(self.selected)
    }

    pub fn session_of_the_panel(&self) -> Option<&Arc<TaskSession>> {
        self.state.session(self.panel_session()?)
    }

    pub(crate) fn panel_session_in_sight(&self) -> Option<SessionId> {
        match self.frame.panel_is_apart {
            true => self.panel_session(),
            false => self.shown_session(),
        }
    }

    pub(crate) fn team_of_the_panel(&self) -> Option<&Team> {
        self.state.team(self.panel_session()?)
    }

    pub fn keep_the_panel_with(&mut self, session: Option<SessionId>, cx: &mut Context<Self>) {
        self.frame.panel_stays_with = session.filter(|_| self.frame.panel_is_apart);
        for id in self.in_use() {
            self.load_history(id, cx);
        }
        self.look_for_a_terminal(cx);
        self.follow_git(&[], cx);
        cx.notify();
    }

    pub(super) fn reveal_panel_of(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let stays = self.panel_stays_with().filter(|kept| *kept == session);
        self.reveal_panel(cx);
        self.frame.panel_stays_with = stays;
    }

    pub(crate) fn show_panel_of(
        &mut self,
        session: SessionId,
        tab: PanelTab,
        cx: &mut Context<Self>,
    ) {
        let stays = self.panel_stays_with().filter(|kept| *kept == session);
        self.show_panel(tab, cx);
        self.frame.panel_stays_with = stays;
    }

    pub(super) fn types_in_the_terminal(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.frame.panel_is_apart {
            let types = Some(session);
            return cx.emit(PanelWanted { types });
        }
        self.terminals.update(cx, |terminals, cx| {
            terminals.focus_active(session, window, cx);
        });
    }

    pub(super) fn in_use(&self) -> impl Iterator<Item = SessionId> + use<> {
        let kept = self.panel_stays_with();
        let is_apart = kept.filter(|id| !self.has_a_column(*id));
        self.in_columns().chain(is_apart)
    }

    pub(super) fn is_in_use(&self, id: SessionId) -> bool {
        self.in_use().any(|known| known == id)
    }

    pub(super) fn calls_the_panel(&self, cx: &mut Context<Self>) -> bool {
        if self.frame.panel_is_apart {
            cx.emit(PanelWanted { types: None });
        }
        self.frame.panel_is_apart
    }
}
