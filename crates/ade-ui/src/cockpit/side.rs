use std::path::Path;

use ade_core::{SessionId, Surface};
use gpui_kit::{App, Context, Window};

use super::frame::Lead;
use super::{CenterView, Cockpit, PanelTab};
use crate::closed::Part;
use crate::week;

const A_SCORE_FROM: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Room {
    Beside,
    Whole,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Lent {
    session: SessionId,
    room: Room,
    tab: PanelTab,
    hidden: bool,
    lead: Lead,
}

impl Cockpit {
    pub fn panel_is_whole(&self) -> bool {
        self.terminal_maximized
            && !self.frame.panel_is_apart
            && !self.panel_collapsed
            && matches!(self.panel_tab(), PanelTab::Terminal | PanelTab::Team)
            && self.view == CenterView::Session
    }

    pub fn terminal_maximized(&self) -> bool {
        self.panel_is_whole() && self.panel_tab() == PanelTab::Terminal
    }

    pub fn team_is_whole(&self) -> bool {
        self.panel_is_whole() && self.panel_tab() == PanelTab::Team
    }

    pub fn show_the_whole_team(&mut self, cx: &mut Context<Self>) {
        if self.show_team(cx) {
            self.terminal_maximized = true;
        }
    }

    pub fn show_the_team_it_called(&mut self, cx: &mut Context<Self>) {
        let helpers = self.picture_of_the_team();
        let helpers = helpers.map_or(0, |picture| picture.members.len());
        match helpers >= A_SCORE_FROM && !self.frame.panel_is_apart {
            true => self.show_the_whole_team(cx),
            false => {
                self.show_team(cx);
            }
        }
    }

    pub fn panel_tab(&self) -> PanelTab {
        if self.has_the_chat_aside() {
            return PanelTab::Chat;
        }
        match self.panel_tab {
            PanelTab::Team if self.team_of_the_panel().is_none() => PanelTab::Changes,
            PanelTab::Terminal if self.frame.has_no_terminal => PanelTab::Changes,
            PanelTab::Files if !Part::Code.is_open() => PanelTab::Commits,
            tab => tab,
        }
    }

    pub fn turn_the_panel_to(&mut self, tab: PanelTab) {
        self.frame.chat_is_aside = tab == PanelTab::Chat;
        if tab == PanelTab::Chat {
            return;
        }
        self.panel_tab = tab;
        self.frame.has_no_terminal = false;
    }

    pub(super) fn look_for_a_terminal(&mut self, cx: &App) {
        let terminals = self.terminals.read(cx);
        let session = self.panel_session();
        self.frame.has_no_terminal = session.is_some_and(|id| terminals.active(id).is_none());
    }

    pub fn active_surface(&self) -> Option<Surface> {
        if self.services_shown().is_some() {
            return None;
        }
        let session = self.session_of_the_panel()?;
        let project = self.state.project_of(session)?;
        let devices = self.device_surfaces(session.id);
        [self.surface_of_the_agent(), self.surface]
            .into_iter()
            .flatten()
            .find(|surface| project.has_surface(*surface) || devices.contains(surface))
            .or_else(|| project.surfaces.first().copied())
            .or_else(|| devices.first().copied())
    }

    pub fn show_panel(&mut self, tab: PanelTab, cx: &mut Context<Self>) {
        let was_there = self.panel_in_view() && self.panel_tab() == tab;
        self.brings_the_panel(tab, cx);
        if let Some(opened) = tab.opened().filter(|_| !was_there) {
            week::opened(opened, self.pen(), cx);
        }
    }

    fn brings_the_panel(&mut self, tab: PanelTab, cx: &mut Context<Self>) {
        self.turn_the_panel_to(tab);
        self.reveal_panel(cx);
        if tab != PanelTab::Terminal {
            self.terminal_maximized = false;
        }
        cx.notify();
    }

    pub fn show_chat(&mut self, cx: &mut Context<Self>) {
        if !self.panel_is_whole() {
            return;
        }
        self.terminal_maximized = false;
        let whole = self.frame.lent.filter(|lent| lent.room == Room::Whole);
        if let Some(lent) = whole {
            self.give_the_panel_back(lent.session, cx);
            self.give_the_keyboard_to(lent.session, cx);
        }
        cx.notify();
    }

    pub fn show_surface(&mut self, surface: Surface, cx: &mut Context<Self>) {
        self.surface = Some(surface);
        self.services.is_left();
        self.stay_on(surface);
        cx.notify();
    }

    pub fn panel_to_keep(&self) -> (bool, bool) {
        let lent = self.frame.lent.as_ref();
        let before = self.frame.hidden_before_the_code;
        let hidden = before.unwrap_or(self.panel_collapsed);
        let hidden = lent.map_or(hidden, |lent| lent.hidden);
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
            let is_the_persons = self.frame.panel_is_the_persons;
            self.brings_the_panel(PanelTab::Changes, cx);
            self.frame.panel_is_the_persons = is_the_persons;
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
        self.show_agent_terminal(window, cx);
        self.links.answering = Some(session);
    }

    pub fn open_agent_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let agents = self
            .shown_session()
            .filter(|session| self.terminals.read(cx).agent(*session).is_some());
        if let Some(session) = agents {
            self.lend_the_panel(session, Room::Whole, window, cx);
        }
        agents.is_some()
    }

    pub(super) fn lend_the_panel(
        &mut self,
        session: SessionId,
        room: Room,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lent = self.lent_to(session, room);
        let is_the_persons = self.frame.panel_is_the_persons;
        self.turn_the_panel_to(PanelTab::Terminal);
        self.reveal_panel(cx);
        self.frame.panel_is_the_persons = is_the_persons;
        self.terminal_maximized |= room == Room::Whole;
        self.frame.lent = Some(lent);
        self.terminals.update(cx, |terminals, cx| {
            if let Some(tab) = terminals.agent(session).map(|tab| tab.id) {
                terminals.select(session, tab, cx);
            }
        });
        self.types_in_the_terminal(session, window, cx);
        cx.notify();
    }

    fn lent_to(&self, session: SessionId, room: Room) -> Lent {
        let is_there = self.panel_in_view() && self.panel_tab() == PanelTab::Terminal;
        let before = self.frame.lent.filter(|_| is_there).unwrap_or(Lent {
            session,
            room,
            tab: self.panel_tab(),
            hidden: self.panel_collapsed,
            lead: self.frame.lead,
        });
        Lent {
            session,
            room,
            ..before
        }
    }

    pub fn give_the_panel_back(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.shown_session() != Some(session) {
            return;
        }
        let was_open = self.agents_tab_is_open(session, cx);
        self.terminals
            .update(cx, |terminals, cx| terminals.put_the_agents_away(cx));
        let lent = self.frame.lent.take_if(|lent| lent.session == session);
        let Some(lent) = lent.filter(|_| was_open) else {
            return;
        };
        self.turn_the_panel_to(lent.tab);
        self.panel_collapsed = lent.hidden;
        self.terminal_maximized = false;
        self.frame.lead = lent.lead;
        self.show_the_first_work(cx);
        cx.notify();
    }
}
