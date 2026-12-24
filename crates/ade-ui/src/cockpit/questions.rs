use std::collections::HashMap;
use std::time::{Duration, Instant};

use ade_core::{AgentKind, SessionId, UserReply};
use gpui_kit::{App, Context, Task};

use super::{Change, Cockpit, PanelTab};
use crate::motion;

const LOOKS_EVERY: Duration = Duration::from_millis(500);
const ANSWERED_AFTER: usize = 6;
const STANDS_AT_REST: Duration = Duration::from_secs(3);
const STANDS_WHILE_AT_WORK: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(super) struct OnScreen {
    looks: HashMap<SessionId, Task<()>>,
    found: HashMap<SessionId, Task<()>>,
    told: HashMap<SessionId, Task<()>>,
}

impl OnScreen {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.looks.remove(&id);
        self.found.remove(&id);
        self.told.remove(&id);
    }
}

#[derive(Default)]
struct Standing {
    question: String,
    since: Option<Instant>,
}

impl Standing {
    fn stands_for(&mut self, question: String, now: Instant) -> Duration {
        if self.question != question || self.since.is_none() {
            self.question = question;
            self.since = Some(now);
        }
        let since = self.since.unwrap_or(now);
        now.saturating_duration_since(since)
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

    pub(super) fn look_for_a_question(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.links.on_screen.looks.contains_key(&id) {
            return;
        }
        let looking = cx.spawn(async move |this, cx| {
            let mut standing = Standing::default();
            loop {
                cx.background_executor().timer(LOOKS_EVERY).await;
                let goes_on = this.update(cx, |this, cx| {
                    let goes_on = this.looks_at_the_screen(id, &mut standing, cx);
                    if !goes_on {
                        this.links.on_screen.looks.remove(&id);
                    }
                    goes_on
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        });
        self.links.on_screen.looks.insert(id, looking);
    }

    fn looks_at_the_screen(
        &mut self,
        id: SessionId,
        standing: &mut Standing,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some(session), Some(view)) = (
            self.state.session(id),
            self.terminals.read(cx).running_agent(id, cx),
        ) else {
            return false;
        };
        if session.agent != AgentKind::Claude {
            return false;
        }
        view.update(cx, |view, _| view.waits_for_more());
        if !view.read(cx).shows_a_choice() {
            return false;
        }
        let is_covered = self.has_open_card(id)
            || session.trouble.is_some()
            || session.asks_in_its_terminal()
            || self.sees_the_agent(id, cx) && cx.active_window().is_some();
        let patience = match session.main_agent_works() {
            true => STANDS_WHILE_AT_WORK,
            false => STANDS_AT_REST,
        };
        let now = motion::now(cx);
        let question = view.read(cx).question();
        if standing.stands_for(question, now) >= patience && !is_covered {
            self.reply(UserReply::AsksInTerminal { session_id: id });
            return false;
        }
        true
    }

    fn takes_no_message(&self, id: SessionId, cx: &App) -> bool {
        self.terminals
            .read(cx)
            .running_agent(id, cx)
            .is_some_and(|view| view.read(cx).takes_no_message())
    }

    pub(super) fn finds_a_choice(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        let is_claude = self
            .state
            .session(id)
            .is_some_and(|session| session.agent == AgentKind::Claude);
        if !is_claude || !self.takes_no_message(id, cx) {
            return false;
        }
        let watch = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOKS_EVERY).await;
                let is_open = this.update(cx, |this, cx| {
                    let is_open = this.takes_no_message(id, cx);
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

    pub fn sees_the_agent(&self, id: SessionId, cx: &App) -> bool {
        self.shown_session() == Some(id)
            && self.panel_in_view()
            && self.panel_tab() == PanelTab::Terminal
            && self.agents_tab_is_open(id, cx)
    }
}
