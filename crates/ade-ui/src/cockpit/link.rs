use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{
    AgentKind, BusEvent, Effort, PermissionMode, SessionId, TaskSession, UserReply, time,
};
use chrono::{DateTime, Utc};
use gpui_kit::{App, Context};

use super::{Change, Cockpit};
use crate::motion;

const SHIFT_TAB: &str = "\u{1b}[Z";
const ESCAPE: &str = "\u{1b}";
const STOP_PAUSE: Duration = Duration::from_secs(1);
const STARTING: Duration = Duration::from_secs(8);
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
pub enum Link {
    Heard,
    Starting,
    Silent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendBlock {
    NotRunning,
    NotHeard,
    CardOpen,
}

#[derive(Clone, Copy, Debug)]
struct ModeAsk {
    from: PermissionMode,
    to: PermissionMode,
    presses: usize,
    at: DateTime<Utc>,
    retried: bool,
}

#[derive(Clone, Copy, Debug)]
struct Started {
    at: DateTime<Utc>,
    waited: bool,
}

#[derive(Debug, Default)]
pub(super) struct AgentLinks {
    asks: HashMap<SessionId, ModeAsk>,
    started: HashMap<SessionId, Started>,
    stopped: HashMap<SessionId, Instant>,
    queued: HashMap<SessionId, usize>,
    auto: Option<bool>,
}

impl AgentLinks {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.asks.remove(&id);
        self.started.remove(&id);
        self.stopped.remove(&id);
        self.queued.remove(&id);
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

    pub fn has_open_card(&self, id: SessionId) -> bool {
        self.state
            .timeline(id)
            .is_some_and(|timeline| timeline.awaiting_user().is_some())
    }

    pub fn agent_link(&self, session: &TaskSession) -> Link {
        let started = self.links.started.get(&session.id);
        let heard = session
            .heard_at
            .is_some_and(|heard| started.is_none_or(|started| heard >= started.at));
        match started {
            _ if heard => Link::Heard,
            Some(started) if !started.waited => Link::Starting,
            _ => Link::Silent,
        }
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
        let running = self.terminals.read(cx).running_agent(session.id, cx);
        if running.is_none() {
            return Some(SendBlock::NotRunning);
        }
        if session.agent != AgentKind::Claude {
            return None;
        }
        if self.has_open_card(session.id) {
            return Some(SendBlock::CardOpen);
        }
        (self.agent_link(session) != Link::Heard).then_some(SendBlock::NotHeard)
    }

    pub fn can_send(&self, cx: &App) -> bool {
        self.send_block(cx).is_none()
    }

    pub fn can_switch_mode(&self, id: SessionId) -> bool {
        !self.has_open_card(id)
    }

    pub fn can_interrupt(&self, id: SessionId, cx: &App) -> bool {
        self.state
            .session(id)
            .is_some_and(|session| session.agent == AgentKind::Claude && session.main_agent_works())
            && !self.has_open_card(id)
            && self.terminals.read(cx).running_agent(id, cx).is_some()
    }

    pub fn interrupt(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        if !self.can_interrupt(id, cx) {
            return false;
        }
        let now = motion::now(cx);
        let just_sent = self
            .links
            .stopped
            .get(&id)
            .is_some_and(|sent| now.saturating_duration_since(*sent) < STOP_PAUSE);
        let view = self.terminals.read(cx).running_agent(id, cx);
        if let (false, Some(view)) = (just_sent, view) {
            view.update(cx, |view, cx| view.type_text(ESCAPE, cx));
            self.links.stopped.insert(id, now);
        }
        true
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
        if current.permission_mode == mode || !self.can_switch_mode(id) {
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
        let mut session = TaskSession::clone(current);
        session.permission_mode = mode;
        session.agent_mode = None;
        session.touch();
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
                    at: session.updated_at,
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
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }

    pub fn keep_effort(&mut self, id: SessionId, effort: Effort, cx: &mut Context<Self>) {
        let Some(current) = self
            .state
            .session(id)
            .filter(|session| session.effort != Some(effort))
        else {
            return;
        };
        let mut session = TaskSession::clone(current);
        session.effort = Some(effort);
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }

    pub(super) fn agent_started(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let at = time::now();
        self.links.asks.remove(&id);
        self.links.started.insert(id, Started { at, waited: false });
        let pause = cx.background_executor().timer(STARTING);
        cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |this, cx| {
                if let Some(started) = this.links.started.get_mut(&id)
                    && started.at == at
                {
                    started.waited = true;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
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
            if !ask.retried && ask.to != PermissionMode::Auto && self.can_switch_mode(id) {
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
