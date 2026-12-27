mod acts;
mod entry;
mod joined;
mod member;
mod moment;
mod naming;
mod picture;
mod reel;
mod rest;
mod span;
mod word;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};

pub use entry::{Answer, Ask, Back, Edit, Entry, Launch, Report, Step, What};
pub use joined::Joined;
pub use member::{Member, Standing};
pub use moment::{Moment, Part};
pub use picture::{Picture, Touched};
pub use reel::{Reel, Stop};
pub use span::{Span, SpanKind};
pub use word::{Party, Word, WordKind};

pub(crate) use entry::launched_agent;

use crate::ids::EventId;
use crate::letter::Delivery;
use crate::trace::{TraceEvent, TraceKind};
use entry::whole;
use rest::Break;

const MOST_ENTRIES: usize = 3_000;
const MOST_TEAMS: usize = 4;
pub(crate) const STILL_HERE: TimeDelta = TimeDelta::minutes(15);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Team {
    goal: Option<String>,
    asked_at: Option<DateTime<Utc>>,
    entries: Vec<Arc<Entry>>,
    members: HashSet<EventId>,
    let_go: Option<DateTime<Utc>>,
    left_behind: Option<DateTime<Utc>>,
    breaks: Vec<Break>,
    revision: u64,
}

impl Team {
    pub fn goal(&self) -> Option<&str> {
        self.goal.as_deref()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    pub fn began(&self) -> Option<DateTime<Utc>> {
        let first = self.entries.iter().map(|entry| entry.from).min()?;
        Some(self.asked_at.map_or(first, |asked| asked.min(first)))
    }

    pub fn heard(&self) -> Option<DateTime<Utc>> {
        let last = |entry: &Arc<Entry>| match entry.is_at_once() {
            true => entry.from,
            false => entry.until.unwrap_or(entry.from),
        };
        self.entries.iter().map(last).max()
    }

    pub fn moments(&self) -> Vec<Moment> {
        moment::moments(&self.entries)
    }

    pub fn steps_of(&self, key: Option<EventId>, at: DateTime<Utc>) -> Vec<Arc<Entry>> {
        let owners = self.owners();
        let whose = |by: EventId| owners.get(&by).copied().unwrap_or(by);
        let own = self.entries.iter().filter(|entry| {
            let is_a_step = matches!(entry.what, What::Step(_) | What::Letter(_));
            is_a_step && entry.from <= at && entry.by.map(whose) == key
        });
        own.cloned().collect()
    }

    pub fn launch_of(&self, key: EventId) -> Option<&Launch> {
        let entry = self.entries.iter().find(|entry| entry.id == key)?;
        match &entry.what {
            What::Launch(launch) => Some(launch),
            _ => None,
        }
    }

    fn owners(&self) -> HashMap<EventId, EventId> {
        let known = self.entries.iter().filter_map(|entry| match &entry.what {
            What::Report(report) => report.under.zip(entry.by),
            _ => None,
        });
        known.filter(|(under, by)| under != by).collect()
    }

    pub fn picture(&self, at: DateTime<Utc>) -> Picture {
        self.pictured(&self.moments(), at)
    }

    pub(super) fn pictured(&self, moments: &[Moment], at: DateTime<Utc>) -> Picture {
        let owners = self.owners();
        let mut picture = Picture::blank(self.began().unwrap_or(at), at);
        let mut breaks = self.breaks.iter().filter(|it| it.until <= at).peekable();
        for moment in moments.iter().take_while(|moment| moment.at <= at) {
            while let Some(through) = breaks.next_if(|it| it.from <= moment.at) {
                picture.sleeps(*through);
            }
            picture.see(moment, &owners);
        }
        breaks.for_each(|through| picture.sleeps(*through));
        if let Some(let_go) = self.let_go.filter(|let_go| *let_go <= at) {
            picture.lets_go(let_go);
        }
        if self.left_behind.is_some_and(|left| left <= at) {
            picture.lead_is_done();
        }
        picture.merged = owners;
        picture.tells_nobody_twice();
        picture.settles();
        picture
    }

    fn put(&mut self, entry: Entry) -> bool {
        let entry = Arc::new(entry);
        let known = |other: &Arc<Entry>| other.id == entry.id;
        match self.entries.iter().rposition(known) {
            Some(at) if self.entries[at] == entry || self.entries[at].is_undone_by(&entry) => {
                return false;
            }
            Some(at) => self.entries[at] = entry,
            None => {
                let after = |other: &Arc<Entry>| (other.from, other.id) > (entry.from, entry.id);
                let at = self.entries.iter().rposition(|other| !after(other));
                self.entries.insert(at.map_or(0, |at| at + 1), entry);
                self.forget_old_steps();
            }
        }
        self.revision += 1;
        true
    }

    fn says_it_anew(&mut self, told: &HashMap<EventId, &TraceEvent>) {
        for entry in &mut self.entries {
            let anew = told.get(&entry.id).and_then(|event| Entry::of(event));
            if let Some(anew) = anew.filter(|anew| !entry.is_undone_by(anew)) {
                *entry = Arc::new(anew);
            }
        }
        self.revision += 1;
    }

    fn forget_old_steps(&mut self) {
        if self.entries.len() <= MOST_ENTRIES {
            return;
        }
        if let Some(oldest) = self.entries.iter().position(|entry| entry.is_step()) {
            self.entries.remove(oldest);
        }
    }

    fn welcome(&mut self, member: Option<EventId>) {
        self.members.extend(member);
    }

    fn has_somebody_at_work(&self, at: DateTime<Utc>) -> bool {
        let picture = self.picture(at);
        let everyone = picture.members.iter().chain(&picture.unplaced);
        let mut open = everyone.filter(|member| member.is_open());
        open.any(|member| member.has_a_step() || at - member.heard() < STILL_HERE)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Teams {
    teams: Vec<Team>,
    goal: Option<String>,
    asked_at: Option<DateTime<Utc>>,
    dropped: u64,
    parted: bool,
}

impl Teams {
    pub fn from_events<'a>(events: impl IntoIterator<Item = &'a TraceEvent>) -> Self {
        let mut teams = Self::default();
        for event in events {
            teams.hear(event);
        }
        teams
    }

    pub fn retold<'a>(&self, events: impl IntoIterator<Item = &'a TraceEvent>) -> Self {
        let mut told = Self::from_events(events);
        for team in &mut told.teams {
            let was = |old: &&Team| !old.members.is_disjoint(&team.members);
            team.let_go = self.teams.iter().find(was).and_then(|old| old.let_go);
        }
        told.dropped += self.revision() + 1;
        told
    }

    pub fn says_it_anew(&mut self, told: &HashMap<EventId, &TraceEvent>) {
        for team in &mut self.teams {
            team.says_it_anew(told);
        }
    }

    pub fn all(&self) -> &[Team] {
        &self.teams
    }

    pub fn revision(&self) -> u64 {
        let own = self.teams.iter().map(|team| team.revision);
        own.sum::<u64>() + self.dropped
    }

    pub fn latest(&self) -> Option<&Team> {
        self.teams.last()
    }

    pub fn let_go(&mut self, at: DateTime<Utc>) -> bool {
        let Some(team) = self.teams.last_mut() else {
            return false;
        };
        let at = whole(at);
        if team.let_go.is_some_and(|known| known >= at) {
            return false;
        }
        team.let_go = Some(at);
        team.revision += 1;
        true
    }

    pub fn hear(&mut self, event: &TraceEvent) -> bool {
        if event.kind == TraceKind::Prompt {
            self.prompted(event);
            return false;
        }
        let Some(entry) = Entry::of(event) else {
            return false;
        };
        let Some(place) = self.place_of(&entry) else {
            return false;
        };
        let team = &mut self.teams[place];
        match &entry.what {
            What::Launch(_) => team.welcome(Some(entry.id)),
            _ => team.welcome(entry.by),
        }
        let wakes =
            matches!(&entry.what, What::Letter(letter) if letter.delivery == Delivery::Woke);
        let is_news = team.put(entry);
        if is_news && wakes {
            let mut stirred = self.teams.remove(place);
            if let Some(from) = stirred.left_behind.take() {
                let until = self.asked_at.unwrap_or(from).max(from);
                stirred.breaks.push(Break { from, until });
            }
            self.teams.push(stirred);
            self.parted = false;
        }
        is_news
    }

    fn prompted(&mut self, event: &TraceEvent) {
        let at = whole(event.started_at);
        self.goal = Some(event.summary.clone()).filter(|goal| !goal.is_empty());
        self.asked_at = Some(at);
        self.parted = self.teams.last().is_none_or(|team| {
            let was_there = team.began().is_some_and(|began| began < at);
            was_there && !team.has_somebody_at_work(at)
        });
        let last = self.teams.last_mut().filter(|_| self.parted);
        if let Some(team) = last.filter(|team| team.left_behind.is_none()) {
            team.left_behind = Some(at);
            team.revision += 1;
        }
    }

    fn home_of(&self, member: EventId) -> Option<usize> {
        let knows = |team: &Team| team.members.contains(&member);
        self.teams.iter().rposition(knows)
    }

    fn place_of(&mut self, entry: &Entry) -> Option<usize> {
        let known = |team: &Team| team.entries.iter().any(|other| other.id == entry.id);
        if let Some(place) = self.teams.iter().rposition(known) {
            return Some(place);
        }
        if let Some(place) = entry.by.and_then(|by| self.home_of(by)) {
            return Some(place);
        }
        if let What::Letter(letter) = &entry.what
            && letter.delivery == Delivery::Woke
            && let Some(place) = letter.member.and_then(|member| self.home_of(member))
        {
            return Some(place);
        }
        let joins = matches!(entry.what, What::Launch(_)) || entry.by.is_some();
        if joins && (self.parted || self.teams.is_empty()) {
            self.open_a_team();
        }
        let last = self.teams.len().checked_sub(1)?;
        (joins || !self.parted).then_some(last)
    }

    fn open_a_team(&mut self) {
        self.teams.push(Team {
            goal: self.goal.clone(),
            asked_at: self.asked_at,
            ..Team::default()
        });
        self.parted = false;
        if self.teams.len() > MOST_TEAMS {
            let oldest = self.teams.remove(0);
            self.dropped += oldest.revision;
        }
    }
}
