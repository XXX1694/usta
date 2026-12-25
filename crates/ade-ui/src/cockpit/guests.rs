use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, BusEvent, Guest, GuestWish, SessionChange, SessionId, TaskSession,
};
use ade_words::Told;
use gpui_kit::{Context, Window};

use super::{Availability, CenterView, Cockpit, PanelTab};
use crate::terminals::AGENT_TAB;

impl Cockpit {
    pub fn is_a_guest(&self, id: SessionId) -> bool {
        let session = self.state.session(id);
        session.is_some_and(|session| session.agent == AgentKind::Acp)
    }

    pub fn has_a_guest(&self, id: SessionId) -> bool {
        let session = self.state.session(id);
        session.is_some_and(|session| session.agent == AgentKind::Acp && session.is_active())
    }

    pub fn sees_the_changes(&self, id: SessionId) -> bool {
        self.shown_session() == Some(id)
            && self.panel_in_view()
            && self.panel_tab() == PanelTab::Changes
    }

    pub fn availability_of(&self, guest: &Guest) -> Availability {
        let known = ade_host::known_guest(&guest.id).filter(|_| guest.line.is_none());
        match (known, &self.guests) {
            (Some(known), Some(here)) => here.contains(&known.command).into(),
            _ => Availability::Unknown,
        }
    }

    pub(super) fn wishes(&self, id: SessionId, wish: GuestWish) -> bool {
        let bus = self.bus.as_ref().filter(|_| self.has_a_guest(id));
        bus.map(|bus| bus.asks_a_guest(id, wish)).is_some()
    }

    pub(super) fn says_to_the_guest(&self, id: SessionId, text: &str) -> bool {
        self.wishes(id, GuestWish::Say(text.to_owned()))
    }

    pub fn choose_for_the_guest(&self, id: SessionId, setting: Option<String>, value: String) {
        self.wishes(id, GuestWish::Choose { setting, value });
    }

    pub(super) fn launch_a_guest(
        &mut self,
        mut session: TaskSession,
        front: bool,
        cx: &mut Context<Self>,
    ) -> SessionId {
        session.does(Told::NoMessagesYet);
        let id = session.id;
        self.loaded.insert(id);
        self.dispatch(BusEvent::Session(Arc::new(session.clone())), cx);
        self.guest_begins(&session, None, cx);
        if front {
            self.turns_to(id);
            self.links.begun = Some(id);
            self.view = CenterView::Session;
        }
        self.follow_git(&[], cx);
        cx.notify();
        id
    }

    fn guest_begins(
        &mut self,
        session: &TaskSession,
        conversation: Option<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let start = self.terminals.update(cx, |terminals, cx| {
            if session.slot.is_some() {
                terminals.share_caches(session.id);
            }
            terminals.guest_start(session, conversation, cx)
        });
        let Some(start) = start else {
            return false;
        };
        self.agent_started(session.id, cx);
        let Some(bus) = &self.bus else {
            return false;
        };
        bus.asks_a_guest(session.id, GuestWish::Begin(Box::new(start)));
        true
    }

    pub fn open_the_guest(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.state.session(id) else {
            return;
        };
        let guest = session.guest.as_ref();
        let known = guest.and_then(|guest| ade_host::known_guest(&guest.id));
        let own = guest.and_then(|guest| guest.line.as_deref()?.split_whitespace().next());
        let Some(line) = own.or(known.map(|known| known.command.as_str())) else {
            return;
        };
        let (line, folder) = (line.to_owned(), session.project_root.clone());
        self.terminals.update(cx, |terminals, cx| {
            terminals.run_line(id, &folder, AGENT_TAB, &line, window, cx);
        });
        self.open_terminal_of(id, window, cx);
    }

    pub(super) fn guest_goes_on(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        let Some(session) = self.state.session(id).cloned() else {
            return false;
        };
        if session.is_active() {
            return false;
        }
        let conversation = session.agent_session.clone();
        let conversation = conversation.filter(|_| self.returns(id));
        let again = SessionChange::Settled {
            status: AgentStatus::Idle,
            note: match conversation {
                Some(_) => Told::Resuming.into(),
                None => Told::NoMessagesYet.into(),
            },
            trouble: None,
        };
        self.change(id, &again, cx);
        self.guest_begins(&session, conversation, cx)
    }
}
