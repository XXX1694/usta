use std::collections::HashMap;

use ade_core::team::Member;
use ade_core::{EventId, Picture};

use super::eye::Eye;
use super::plan::Plan;
use super::scale::{Lanes, Scale};
use super::who::Cast;
use super::words::{Urgent, urgent};
use crate::glance::{Glance, Hand};

pub(super) struct Around<'a> {
    pub(super) picture: &'a Picture,
    pub(super) whole: &'a Picture,
    pub(super) cast: &'a Cast,
    pub(super) tools: &'a HashMap<EventId, String>,
    pub(super) beside: Option<EventId>,
    pub(super) plan: &'a Plan<'a>,
    pub(super) scale: Scale,
    pub(super) lanes: Lanes,
    pub(super) eye: &'a Eye<'a>,
    pub(super) line: f32,
    pub(super) pointed: (Glance, Hand),
    pub(super) is_a_score: bool,
}

impl Around<'_> {
    pub(super) fn urgent(&self, member: &Member) -> Option<Urgent> {
        let ask = member.asks().first();
        let tool = ask.and_then(|ask| self.tools.get(&ask.id));
        let told = urgent(member, self.picture, tool.map(String::as_str))?;
        Some(told.near(self.cast))
    }

    pub(super) fn is_asked_beside(&self, member: &Member) -> bool {
        let ask = member.asks().first().map(|ask| ask.id);
        ask.is_some() && self.beside == ask
    }
}
