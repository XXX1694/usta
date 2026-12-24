use std::collections::HashMap;

use ade_core::team::Member;
use ade_core::{EventId, Picture};

use super::eye::Eye;
use super::look::Look;
use super::plan::{Key, Plan};
use super::scale::{Lanes, Scale};
use super::spots::Spot;
use super::view::Turn;
use super::who::Cast;
use super::words::{Urgent, urgent};

pub(super) struct Around<'a> {
    pub(super) picture: &'a Picture,
    pub(super) whole: &'a Picture,
    pub(super) cast: &'a Cast,
    pub(super) tools: &'a HashMap<EventId, String>,
    pub(super) beside: Option<EventId>,
    pub(super) found: Option<Option<EventId>>,
    pub(super) plan: &'a Plan<'a>,
    pub(super) scale: Scale,
    pub(super) lanes: Lanes,
    pub(super) spots: &'a HashMap<Key, Spot>,
    pub(super) eye: &'a Eye<'a>,
    pub(super) turn: Turn,
    pub(super) look: Look,
    pub(super) rewinds: Option<f32>,
    pub(super) fresh: f32,
    pub(super) before: Option<&'a Picture>,
}

impl Around<'_> {
    pub(super) fn urgent(&self, member: &Member) -> Option<Urgent> {
        let ask = member.asks().first();
        let tool = ask.and_then(|ask| self.tools.get(&ask.id));
        let told = urgent(member, self.picture, tool.map(String::as_str))?;
        Some(told.near(self.cast))
    }

    pub(super) fn uncovered(&self, key: Key, spot: Spot) -> f32 {
        if key.is_none() {
            return 1.0;
        }
        if let Some(line) = self.rewinds {
            let from = spot.icon.max(self.lanes.left).min(spot.name);
            let past = self.lanes.at(line) - from;
            return (past / (spot.name + spot.wide - from)).clamp(0.0, 1.0);
        }
        let was_there = self.before.is_none_or(|before| before.who(key).is_some());
        if was_there { 1.0 } else { self.fresh }
    }

    pub(super) fn is_asked_beside(&self, member: &Member) -> bool {
        let ask = member.asks().first().map(|ask| ask.id);
        ask.is_some() && self.beside == ask
    }
}
