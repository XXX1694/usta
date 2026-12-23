use std::collections::HashMap;
use std::time::Duration;

use ade_core::{AgentKind, SessionId, UserReply};
use gpui_kit::{App, Context, Task};

use super::{Change, Cockpit, PanelTab};

const LOOKS_EVERY: Duration = Duration::from_millis(500);
const ANSWERED_AFTER: usize = 6;

#[derive(Default)]
pub(super) struct OnScreen {
    found: HashMap<SessionId, Task<()>>,
    told: HashMap<SessionId, Task<()>>,
}

impl OnScreen {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.found.remove(&id);
        self.told.remove(&id);
    }
}

impl Cockpit {
    fn shows_a_choice(&self, id: SessionId, cx: &App) -> bool {
        self.terminals
            .read(cx)
            .running_agent(id, cx)
            .is_some_and(|view| view.read(cx).shows_a_choice())
    }

    pub fn asks_in_the_terminal(&self, id: SessionId) -> bool {
        self.links.on_screen.found.contains_key(&id) || self.is_told_to_ask(id)
    }

    fn is_told_to_ask(&self, id: SessionId) -> bool {
        let session = self.state.session(id);
        session.is_some_and(|session| session.asks_in_its_terminal()) && !self.has_open_card(id)
    }

    pub(super) fn follow_questions(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        for change in changes {
            let Change::Session(id) = *change else {
                continue;
            };
            if !self.is_told_to_ask(id) {
                self.links.on_screen.told.remove(&id);
            } else if !self.links.on_screen.told.contains_key(&id) {
                let watch = self.watch_for_the_answer(id, cx);
                self.links.on_screen.told.insert(id, watch);
            }
        }
    }

    fn watch_for_the_answer(&self, id: SessionId, cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let mut was_seen = false;
            let mut looks_without = 0;
            while !was_seen || looks_without < ANSWERED_AFTER {
                let Ok(is_open) = this.update(cx, |this, cx| this.shows_a_choice(id, cx)) else {
                    return;
                };
                was_seen |= is_open;
                looks_without = if is_open { 0 } else { looks_without + 1 };
                cx.background_executor().timer(LOOKS_EVERY).await;
            }
            this.update(cx, |this, _| {
                this.reply(UserReply::AnsweredInTerminal { session_id: id });
                this.links.on_screen.told.remove(&id);
            })
            .ok();
        })
    }

    pub(super) fn finds_a_choice(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        let is_claude = self
            .state
            .session(id)
            .is_some_and(|session| session.agent == AgentKind::Claude);
        if !is_claude || !self.shows_a_choice(id, cx) {
            return false;
        }
        let watch = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOKS_EVERY).await;
                let is_open = this.update(cx, |this, cx| {
                    let is_open = this.shows_a_choice(id, cx);
                    if !is_open {
                        this.links.on_screen.found.remove(&id);
                        cx.notify();
                    }
                    is_open
                });
                if !is_open.unwrap_or(false) {
                    return;
                }
            }
        });
        self.links.on_screen.found.insert(id, watch);
        cx.notify();
        true
    }

    pub(super) fn sees_the_agent(&self, id: SessionId, cx: &App) -> bool {
        let terminals = self.terminals.read(cx);
        let is_the_agents = terminals.active(id).is_some_and(|tab| tab.agent);
        self.shown_session() == Some(id)
            && self.panel_in_view()
            && self.panel_tab() == PanelTab::Terminal
            && is_the_agents
    }
}
