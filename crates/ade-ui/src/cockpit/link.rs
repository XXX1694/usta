use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ade_core::strangers::Strangers;
use ade_core::{
    AgentKind, Effort, GuestWish, PermissionMode, SessionChange, SessionId, TaskSession,
    TimelineItem, TracePayload, UserReply, time,
};
use chrono::{DateTime, Utc};
use gpui_kit::{App, Context};

use super::answers::{SaidBack, Sent};
use super::questions::OnScreen;
use super::start::{Link, Started};
use super::{Change, Cockpit};
use crate::motion;

const SHIFT_TAB: &str = "\u{1b}[Z";
pub(super) const ESCAPE: &str = "\u{1b}";
const STOP_PAUSE: Duration = Duration::from_secs(1);
const DELETES_A_LINE: &str = "\u{15}";
const LEAST_WIDTH: usize = 40;
const MOST_LINES: usize = 1_000;
const WITH_AUTO: [PermissionMode; 4] = [
    PermissionMode::Default,
    PermissionMode::AcceptEdits,
    PermissionMode::Plan,
    PermissionMode::Auto,
];
const WITHOUT_AUTO: [PermissionMode; 3] = [
    PermissionMode::Default,
    PermissionMode::AcceptEdits,
    PermissionMode::Plan,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendBlock {
    NotRunning,
    NotHeard,
    CardOpen,
    Asks,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ModeAsk {
    from: PermissionMode,
    to: PermissionMode,
    presses: usize,
    at: DateTime<Utc>,
    retried: bool,
}

#[derive(Default)]
pub(super) struct AgentLinks {
    pub(super) config: Option<PathBuf>,
    pub(super) asks: HashMap<SessionId, ModeAsk>,
    pub(super) started: HashMap<SessionId, Started>,
    pub(super) sent: HashMap<SessionId, Sent>,
    pub(super) said_back: RefCell<SaidBack>,
    pub(super) on_screen: OnScreen,
    stopped: HashMap<SessionId, Instant>,
    given_back: HashSet<SessionId>,
    queued: HashMap<SessionId, usize>,
    pub(super) typed: HashMap<SessionId, usize>,
    pub(super) answering: Option<SessionId>,
    pub(super) begun: Option<SessionId>,
    auto: Option<bool>,
}

fn lines_taken_by(text: &str) -> usize {
    let lines = text.lines();
    lines
        .map(|line| line.chars().count() / LEAST_WIDTH + 1)
        .sum()
}

impl AgentLinks {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.asks.remove(&id);
        self.started.remove(&id);
        self.sent.remove(&id);
        self.on_screen.forget(id);
        if self.answering == Some(id) {
            self.answering = None;
        }
        self.stopped.remove(&id);
        self.given_back.remove(&id);
        self.queued.remove(&id);
        self.typed.remove(&id);
    }
}

fn mode_steps(cycle: &[PermissionMode], from: PermissionMode, to: PermissionMode) -> Option<usize> {
    let place = |mode| cycle.iter().position(|known| *known == mode);
    let (from, to) = (place(from)?, place(to)?);
    Some((to + cycle.len() - from) % cycle.len())
}

fn lands_on(
    cycle: &[PermissionMode],
    from: PermissionMode,
    presses: usize,
) -> Option<PermissionMode> {
    let from = cycle.iter().position(|known| *known == from)?;
    cycle.get((from + presses) % cycle.len()).copied()
}

impl Cockpit {
    fn mode_cycle(&self) -> &'static [PermissionMode] {
        match self.links.auto {
            Some(false) => &WITHOUT_AUTO,
            _ => &WITH_AUTO,
        }
    }

    pub fn offered_modes(&self, current: PermissionMode) -> Vec<PermissionMode> {
        PermissionMode::ALL
            .into_iter()
            .filter(|mode| {
                *mode != PermissionMode::Auto
                    || current == PermissionMode::Auto
                    || self.links.auto == Some(true)
            })
            .collect()
    }

    pub fn offers_auto(&self, id: SessionId) -> bool {
        let asks_a_person = self.state.session(id).is_some_and(|session| {
            session.agent == AgentKind::Claude
                && !session
                    .strangers
                    .as_ref()
                    .is_some_and(Strangers::are_watched)
                && matches!(
                    session.permission_mode,
                    PermissionMode::Default | PermissionMode::AcceptEdits
                )
        });
        asks_a_person && self.links.auto != Some(false)
    }

    pub(crate) fn waits_for_auto(&mut self, id: SessionId) {
        let Some(session) = self.state.session(id) else {
            return;
        };
        let nothing_changes = WITHOUT_AUTO.len();
        let ask = ModeAsk {
            from: session.permission_mode,
            to: PermissionMode::Auto,
            presses: nothing_changes,
            at: time::now(),
            retried: true,
        };
        self.links.asks.insert(id, ask);
    }

    pub fn has_open_card(&self, id: SessionId) -> bool {
        self.state
            .timeline(id)
            .is_some_and(|timeline| timeline.awaiting_user().is_some())
    }

    pub fn send_block(&self, cx: &App) -> Option<SendBlock> {
        match self.selected {
            Some(id) => self.send_block_for(id, cx),
            None => Some(SendBlock::NotRunning),
        }
    }

    pub fn send_block_for(&self, id: SessionId, cx: &App) -> Option<SendBlock> {
        let Some(session) = self.state.session(id) else {
            return Some(SendBlock::NotRunning);
        };
        if session.was_let_go() || !self.has_agent(session.id, cx) {
            return Some(SendBlock::NotRunning);
        }
        if !session.talks_in_the_chat() {
            return None;
        }
        if self.has_open_card(session.id) {
            return Some(SendBlock::CardOpen);
        }
        if self.agent_link(session) != Link::Heard || self.is_asked_beside(id) {
            return Some(SendBlock::NotHeard);
        }
        if self.is_a_guest(id) {
            return None;
        }
        let may_ask = self.asks_in_the_terminal(id) || self.lies_unseen(id);
        may_ask.then_some(SendBlock::Asks)
    }

    pub fn can_send(&self, cx: &App) -> bool {
        self.send_block(cx).is_none()
    }

    pub fn can_switch_mode(&self, id: SessionId, cx: &App) -> bool {
        matches!(
            self.send_block_for(id, cx),
            None | Some(SendBlock::NotRunning)
        ) && !self.has_open_card(id)
    }

    pub fn can_interrupt(&self, id: SessionId, cx: &App) -> bool {
        self.state
            .session(id)
            .is_some_and(|session| session.talks_in_the_chat() && session.main_agent_works())
            && !self.has_open_card(id)
            && self.has_agent(id, cx)
    }

    pub fn interrupt(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        if !self.can_interrupt(id, cx) {
            return false;
        }
        if self.has_a_guest(id) {
            return self.wishes(id, GuestWish::Stop);
        }
        let now = motion::now(cx);
        let just_sent = self
            .links
            .stopped
            .get(&id)
            .is_some_and(|sent| now.saturating_duration_since(*sent) < STOP_PAUSE);
        let view = self.terminals.read(cx).running_agent(id, cx);
        if let (false, Some(view)) = (just_sent, view) {
            if !self.stops_behind_the_side_talk(id, &view, cx) {
                view.update(cx, |view, cx| view.type_text(ESCAPE, cx));
            }
            self.links.stopped.insert(id, now);
            self.links.given_back.insert(id);
        }
        true
    }

    pub(super) fn clears_what_was_given_back(&mut self, id: SessionId) -> Option<String> {
        if !self.links.given_back.remove(&id) {
            return None;
        }
        let last = self.state.timeline(id).and_then(|timeline| {
            let mut told = timeline.items().iter().rev();
            told.find_map(|item| match item {
                TimelineItem::Prompt(event) => match &event.payload {
                    TracePayload::Text { text } => Some(lines_taken_by(text)),
                    _ => None,
                },
                _ => None,
            })
        });
        let lines = last.unwrap_or(1).min(MOST_LINES);
        Some(DELETES_A_LINE.repeat(lines * 2))
    }

    pub fn note_queued(&mut self, id: SessionId, count: usize) {
        match count {
            0 => self.links.queued.remove(&id),
            count => self.links.queued.insert(id, count),
        };
    }

    pub fn queued_for(&self, id: SessionId) -> usize {
        self.links.queued.get(&id).copied().unwrap_or(0)
    }

    pub fn queued_messages(&self) -> usize {
        self.links.queued.values().sum()
    }

    pub fn switch_mode(&mut self, id: SessionId, mode: PermissionMode, cx: &mut Context<Self>) {
        let Some(current) = self.state.session(id).cloned() else {
            return;
        };
        let is_free = self.can_switch_mode(id, cx) && !self.finds_a_choice(id, cx);
        if current.permission_mode == mode || !is_free {
            return;
        }
        self.press_mode(&current, mode, false, cx);
    }

    fn press_mode(
        &mut self,
        current: &TaskSession,
        mode: PermissionMode,
        retried: bool,
        cx: &mut Context<Self>,
    ) {
        let id = current.id;
        let claude = self
            .terminals
            .read(cx)
            .running_agent(id, cx)
            .filter(|_| current.agent == AgentKind::Claude);
        if let Some(view) = claude {
            let Some(presses) = mode_steps(self.mode_cycle(), current.permission_mode, mode) else {
                return;
            };
            view.update(cx, |view, cx| {
                view.type_text(&SHIFT_TAB.repeat(presses), cx)
            });
            self.links.asks.insert(
                id,
                ModeAsk {
                    from: current.permission_mode,
                    to: mode,
                    presses,
                    at: time::now(),
                    retried,
                },
            );
        }
        self.reply(UserReply::PermissionMode {
            session_id: id,
            mode,
        });
        if self.terminals.read(cx).tabs(id).is_empty() {
            return;
        }
        self.change(id, &SessionChange::Mode(mode), cx);
    }

    pub fn keep_effort(&mut self, id: SessionId, effort: Effort, cx: &mut Context<Self>) {
        self.change(id, &SessionChange::Effort(effort), cx);
    }

    pub(super) fn confirm_modes(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        for change in changes {
            let Change::Session(id) = *change else {
                continue;
            };
            let Some(session) = self.state.session(id).cloned() else {
                continue;
            };
            let Some(actual) = session.agent_mode else {
                continue;
            };
            if actual == PermissionMode::Auto {
                self.links.auto = Some(true);
            }
            let Some(ask) = self.links.asks.get(&id).copied() else {
                continue;
            };
            if session.updated_at <= ask.at {
                continue;
            }
            self.links.asks.remove(&id);
            if actual == ask.to {
                continue;
            }
            let explained = self.links.auto != Some(true)
                && lands_on(&WITHOUT_AUTO, ask.from, ask.presses) == Some(actual);
            if !explained {
                continue;
            }
            self.links.auto = Some(false);
            let is_free = self.can_switch_mode(id, cx) && !self.finds_a_choice(id, cx);
            if !ask.retried && ask.to != PermissionMode::Auto && is_free {
                self.press_mode(&session, ask.to, true, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PermissionMode::{AcceptEdits, Auto, Default, Plan};

    #[test]
    fn the_mode_cycle_follows_shift_tab_in_claude_code() {
        assert_eq!(mode_steps(&WITH_AUTO, Default, Default), Some(0));
        assert_eq!(mode_steps(&WITH_AUTO, Default, AcceptEdits), Some(1));
        assert_eq!(mode_steps(&WITH_AUTO, Default, Plan), Some(2));
        assert_eq!(mode_steps(&WITH_AUTO, Default, Auto), Some(3));
        assert_eq!(mode_steps(&WITH_AUTO, Plan, Default), Some(2));
        assert_eq!(mode_steps(&WITH_AUTO, Auto, Default), Some(1));
        assert_eq!(mode_steps(&WITH_AUTO, AcceptEdits, Default), Some(3));
    }

    #[test]
    fn an_account_without_auto_has_a_shorter_cycle() {
        assert_eq!(mode_steps(&WITHOUT_AUTO, Plan, Default), Some(1));
        assert_eq!(mode_steps(&WITHOUT_AUTO, AcceptEdits, Default), Some(2));
        assert_eq!(mode_steps(&WITHOUT_AUTO, Default, Auto), None);
        assert_eq!(lands_on(&WITHOUT_AUTO, Plan, 2), Some(AcceptEdits));
        assert_eq!(lands_on(&WITH_AUTO, Plan, 2), Some(Default));
    }
}
