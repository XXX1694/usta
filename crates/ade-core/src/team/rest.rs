use std::collections::HashMap;

use chrono::{DateTime, TimeDelta, Utc};

use super::member::{Member, Standing};
use super::picture::Picture;
use super::span::Stretch;
use crate::ids::EventId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Break {
    pub(super) from: DateTime<Utc>,
    pub(super) until: DateTime<Utc>,
}

impl Picture {
    pub fn at_rest(mut self) -> Self {
        self.lets_go(self.at);
        self.lead_is_done();
        self.settles();
        self
    }

    pub fn lead_stops(mut self, why: &str) -> Self {
        if self.main.is_open() {
            let heard = self.main.heard();
            self.main.fails(why, heard);
        }
        self
    }

    pub fn lead_was_stopped(mut self) -> Self {
        if self.main.is_open() {
            let heard = self.main.heard();
            self.main.ends(Standing::Stopped, heard);
        }
        self
    }

    pub(super) fn sleeps(&mut self, through: Break) {
        self.lead_is_done();
        let everyone = self.members.iter().chain([&self.main]);
        let heard = everyone.map(Member::heard).max();
        let from = heard.unwrap_or(through.from);
        self.main.wake(through.until);
        self.slept += (through.until - from).max(TimeDelta::zero());
    }

    pub(super) fn tells_nobody_twice(&mut self) {
        let mut awaited: HashMap<String, usize> = HashMap::new();
        for launch in self.members.iter().filter(|it| it.is_yet_to_be_met()) {
            *awaited.entry(launch.kind().to_owned()).or_default() += 1;
        }
        let everyone = std::mem::take(&mut self.members);
        let mut doubled = Vec::new();
        for mut member in everyone {
            let place = awaited.get_mut(member.kind());
            let place = place.filter(|left| **left > 0 && !member.was_launched());
            let Some(left) = place else {
                self.members.push(member);
                continue;
            };
            *left -= 1;
            doubled.push(member.kind().to_owned());
            if member.is_open() && member.asks().is_empty() {
                self.unplaced.push(member);
            } else {
                member.is_a_double = true;
                self.doubles += 1;
                self.members.push(member);
            }
        }
        for launch in self.members.iter_mut().filter(|it| it.is_yet_to_be_met()) {
            launch.is_one_of_several = doubled.iter().any(|kind| kind == launch.kind());
        }
    }

    pub(super) fn lead_is_done(&mut self) {
        if self.main.is_open() {
            let heard = self.main.heard();
            self.main.ends(Standing::Done, heard);
        }
    }

    pub(super) fn lets_go(&mut self, at: DateTime<Utc>) {
        for member in &mut self.members {
            if member.is_open() && member.heard() <= at {
                let heard = member.heard();
                member.ends(Standing::Left, heard);
            }
        }
    }

    pub(super) fn settles(&mut self) {
        let at = self.at;
        let open: Vec<(Option<EventId>, EventId)> = self
            .members
            .iter()
            .filter(|member| member.is_open() && !member.is_a_double)
            .filter_map(|member| Some((member.launched_by(), member.key()?)))
            .collect();
        for member in std::iter::once(&mut self.main).chain(&mut self.members) {
            let key = member.key();
            let own = open.iter().filter(|(by, _)| *by == key);
            let own: Vec<EventId> = own.map(|(_, child)| *child).collect();
            let holds = own.iter().any(|child| member.holds(*child));
            let rests = !member.has_a_step() && (holds || member.is_quiet(at));
            member.waits_for = if rests { own } else { Vec::new() };
        }
        self.finds_who_waited();
    }

    fn finds_who_waited(&mut self) {
        let at_work: Vec<(Option<EventId>, Vec<Stretch>)> = self
            .members
            .iter()
            .map(|member| (member.launched_by(), member.at_work().collect()))
            .collect();
        let at = self.at;
        for member in std::iter::once(&mut self.main).chain(&mut self.members) {
            let key = member.key();
            let own = at_work.iter().filter(|(by, _)| *by == key);
            let own: Vec<Stretch> = own.flat_map(|(_, spans)| spans).copied().collect();
            if !own.is_empty() {
                member.waited_while(own, member.ended().unwrap_or(at));
            }
        }
    }
}
