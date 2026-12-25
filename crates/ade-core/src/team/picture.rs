use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};

use super::entry::{Answer, Back, Entry, What};
use super::member::{Member, Standing};
use super::moment::{Moment, Part};
use super::word::{Party, Word, WordKind};
use crate::ids::EventId;
use crate::letter::{Delivery, Letter};

const MAIN: &str = "claude";

#[derive(Clone, Debug, PartialEq)]
pub struct Touched {
    pub path: String,
    pub by: Vec<Option<EventId>>,
    pub added: u32,
    pub removed: u32,
    pub at: DateTime<Utc>,
}

impl Touched {
    pub fn is_shared(&self) -> bool {
        self.by.len() > 1
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub at: DateTime<Utc>,
    pub began: DateTime<Utc>,
    pub main: Member,
    pub members: Vec<Member>,
    pub words: Vec<Word>,
    pub files: Vec<Touched>,
    pub(super) unplaced: Vec<Member>,
    pub(super) merged: HashMap<EventId, EventId>,
    pub(super) slept: TimeDelta,
}

impl Picture {
    pub(super) fn blank(began: DateTime<Utc>, at: DateTime<Utc>) -> Self {
        Self {
            at,
            began,
            main: Member::met(None, MAIN, began),
            members: Vec::new(),
            words: Vec::new(),
            files: Vec::new(),
            unplaced: Vec::new(),
            merged: HashMap::new(),
            slept: TimeDelta::zero(),
        }
    }

    pub fn member(&self, key: EventId) -> Option<&Member> {
        let mut all = self.members.iter().chain(&self.unplaced);
        all.find(|member| member.key() == Some(key))
    }

    pub fn is_unplaced(&self, key: EventId) -> bool {
        let is_told_by_its_launch = self.merged.contains_key(&key);
        is_told_by_its_launch || self.unplaced.iter().any(|member| member.key() == Some(key))
    }

    pub fn also_heard_as(&self, launch: EventId) -> impl Iterator<Item = EventId> {
        let own = self.merged.iter().filter(move |(_, by)| **by == launch);
        own.map(|(under, _)| *under)
    }

    pub fn counts(&self, key: EventId) -> bool {
        self.each_agent_once()
            .any(|member| member.key() == Some(key))
    }

    pub fn each_agent_once(&self) -> impl Iterator<Item = &Member> {
        let mut members = self.members.iter();
        std::iter::from_fn(move || members.find(|member| !member.is_told_by_a_double))
    }

    pub fn who(&self, key: Option<EventId>) -> Option<&Member> {
        match key {
            Some(key) => self.member(key),
            None => Some(&self.main),
        }
    }

    pub fn is_over(&self) -> bool {
        let mut everyone = self.members.iter().chain([&self.main]);
        !self.members.is_empty() && everyone.all(|member| !member.is_open())
    }

    pub fn ended(&self) -> Option<DateTime<Utc>> {
        let everyone = self.members.iter().chain([&self.main]);
        let last = everyone.filter_map(Member::ended).max();
        last.filter(|_| self.is_over())
    }

    pub fn took(&self) -> TimeDelta {
        self.ended().unwrap_or(self.at) - self.began - self.slept
    }

    pub fn at_work(&self) -> usize {
        let all = self.each_agent_once().map(Member::standing);
        all.filter(|it| matches!(it, Standing::Starts | Standing::Works))
            .count()
    }

    pub fn stopped(&self) -> usize {
        let all = self.each_agent_once().map(Member::standing);
        all.filter(|it| *it == Standing::Stopped).count()
    }

    pub fn busy(&self) -> usize {
        let agents = self.at_work();
        let lead = agents > 0 && self.main.standing() == Standing::Works;
        agents + usize::from(lead)
    }

    pub fn depth(&self, key: EventId) -> usize {
        let mut depth = 1;
        let mut next = self.member(key).and_then(Member::launched_by);
        while let Some(outer) = next
            && depth <= self.members.len()
        {
            depth += 1;
            next = self.member(outer).and_then(Member::launched_by);
        }
        depth
    }

    pub fn launched_by(&self, key: Option<EventId>) -> impl Iterator<Item = &Member> {
        self.members
            .iter()
            .filter(move |member| member.launched_by() == key)
    }

    pub fn files_of(&self, key: Option<EventId>) -> impl Iterator<Item = &Touched> {
        self.files.iter().filter(move |file| file.by.contains(&key))
    }

    pub fn shared_files(&self) -> impl Iterator<Item = &Touched> {
        self.files.iter().filter(|file| file.is_shared())
    }

    pub fn marked(&self) -> HashSet<EventId> {
        let on_one_file = self.shared_files().flat_map(|file| &file.by);
        let mut marked: HashSet<EventId> = on_one_file.copied().flatten().collect();
        let mut named: HashMap<&str, Vec<EventId>> = HashMap::new();
        let mut drivers = Vec::new();
        for member in &self.members {
            let Some(key) = member.key() else {
                continue;
            };
            let name = member.name().unwrap_or(member.task());
            named.entry(name).or_default().push(key);
            if member.drives_a_device() {
                drivers.push(key);
            }
        }
        let alike = named.into_values().chain([drivers]);
        marked.extend(alike.filter(|keys| keys.len() > 1).flatten());
        marked
    }

    fn whoever(&mut self, key: Option<EventId>, entry: &Entry) -> &mut Member {
        let Some(key) = key else {
            return &mut self.main;
        };
        let known = |member: &Member| member.key() == Some(key);
        let at = self.members.iter().position(known).unwrap_or_else(|| {
            let met = Member::met(Some(key), &entry.agent, entry.from);
            self.members.push(met);
            self.members.len() - 1
        });
        &mut self.members[at]
    }

    fn say(&mut self, kind: WordKind, (from, to): (Party, Party), said: &Moment) {
        self.words.push(Word {
            kind,
            from,
            to,
            at: said.at,
            entry: Arc::clone(&said.entry),
        });
    }

    fn launcher(&self, key: Option<EventId>) -> Party {
        Party::of(self.who(key).and_then(Member::launched_by))
    }

    pub(super) fn addressee(&self, letter: &Letter) -> Party {
        if letter.is_for_the_main_agent() {
            return Party::Main;
        }
        if let Some(member) = letter.member {
            return Party::Member(member);
        }
        let to = letter.to.trim_start_matches('@');
        let by_id = |member: &&Member| {
            let id = member.agent_id();
            id.is_some() && (id == letter.reached.as_deref() || id == Some(to))
        };
        let by_name = |member: &&Member| member.name() == Some(to);
        let mut newest = self.members.iter().rev();
        let known = newest.clone().find(by_id).or_else(|| newest.find(by_name));
        match known.and_then(Member::key) {
            Some(key) => Party::Member(key),
            None => Party::Stranger(letter.to.clone()),
        }
    }

    pub(super) fn see(&mut self, moment: &Moment, owners: &HashMap<EventId, EventId>) {
        let by = moment.entry.by;
        let by = by.map(|by| owners.get(&by).copied().unwrap_or(by));
        if moment.part != Part::Closes {
            self.opens(moment, by);
        }
        if moment.part != Part::Opens {
            self.closes(moment, by);
        }
        let mut members = self.members.iter_mut();
        if let Some(member) = members.find(|it| by.is_some() && it.key() == by) {
            member.known_as(moment.entry.agent_id.as_deref());
        }
    }

    fn opens(&mut self, moment: &Moment, by: Option<EventId>) {
        let Moment { entry, at, .. } = moment;
        let at = *at;
        match &entry.what {
            What::Launch(launch) => {
                self.whoever(by, entry).begins(entry, at);
                self.whoever(Some(entry.id), entry).launched(launch, by);
                let parties = (Party::of(by), Party::Member(entry.id));
                self.say(WordKind::Task, parties, moment);
            }
            What::Step(_) => {
                let member = self.whoever(by, entry);
                member.counts_a_step();
                member.begins(entry, at);
            }
            What::Letter(letter) if letter.stranger.is_some() => {
                let from = letter.stranger.clone().unwrap_or_default();
                self.say(
                    WordKind::Message,
                    (Party::Stranger(from), Party::Main),
                    moment,
                );
            }
            What::Letter(letter) => {
                let to = self.addressee(letter);
                let member = self.whoever(by, entry);
                member.counts_a_step();
                member.begins(entry, at);
                self.say(WordKind::Message, (Party::of(by), to), moment);
            }
            What::Ask(_) => {
                self.whoever(by, entry).asks_you(entry, at);
                self.say(WordKind::Ask, (Party::of(by), Party::You), moment);
            }
            What::Said(line) => self.whoever(by, entry).says(entry.id, line, at),
            What::Report(_) | What::Fault(_) => {}
        }
    }

    fn closes(&mut self, moment: &Moment, by: Option<EventId>) {
        let Moment { entry, at, .. } = moment;
        let at = *at;
        match &entry.what {
            What::Launch(launch) => {
                self.whoever(by, entry).finishes(entry, at);
                match &launch.back {
                    Back::With(_) => self.comes_back(moment),
                    Back::Failed(why) => {
                        let member = self.whoever(Some(entry.id), entry);
                        if member.standing() == Standing::Failed {
                            return;
                        }
                        member.fails(why, at);
                        let parties = (Party::Member(entry.id), Party::of(by));
                        self.say(WordKind::Fault, parties, moment);
                    }
                    Back::Stopped => {
                        let member = self.whoever(Some(entry.id), entry);
                        member.ends(Standing::Stopped, at);
                    }
                    Back::NotYet | Back::Apart => {}
                }
            }
            What::Step(step) => {
                self.whoever(by, entry).finishes(entry, at);
                if let Some(edit) = &step.edit {
                    self.touch(&edit.path, by, (edit.added, edit.removed), at);
                }
            }
            What::Letter(letter) => {
                self.whoever(by, entry).finishes(entry, at);
                if letter.delivery == Delivery::Woke
                    && let Party::Member(key) = self.addressee(letter)
                    && let Some(member) = self.members.iter_mut().find(|it| it.key() == Some(key))
                {
                    member.wake(at);
                }
            }
            What::Ask(ask) => {
                let refused = ask.answer == Answer::Refused;
                self.whoever(by, entry).was_answered(entry.id, refused, at);
            }
            What::Report(report) => {
                let to = self.launcher(by);
                let member = self.whoever(by, entry);
                member.known_as(report.agent.as_deref());
                if report.left {
                    let heard = member.heard();
                    member.ends(Standing::Left, heard);
                    return;
                }
                if report.failed && member.standing() == Standing::Failed {
                    member.costs(report.toll);
                    return;
                }
                member.reports(entry, report.toll);
                if report.failed {
                    member.fails(&report.text, at);
                } else {
                    member.ends(Standing::Done, at);
                }
                self.say(WordKind::Report, (Party::of(by), to), moment);
            }
            What::Fault(fault) => {
                let to = self.launcher(by);
                let member = self.whoever(by, entry);
                if member.is_main() && !fault.stops {
                    member.hear(at);
                } else {
                    member.fails(&fault.why, at);
                }
                self.say(WordKind::Fault, (Party::of(by), to), moment);
            }
            What::Said(_) => {}
        }
    }

    fn comes_back(&mut self, moment: &Moment) {
        let entry = &moment.entry;
        let member = self.whoever(Some(entry.id), entry);
        if !member.is_open() {
            return;
        }
        member.reports(entry, None);
        member.ends(Standing::Done, moment.at);
        let parties = (Party::Member(entry.id), self.launcher(Some(entry.id)));
        self.say(WordKind::Report, parties, moment);
    }

    fn touch(
        &mut self,
        path: &str,
        by: Option<EventId>,
        (added, removed): (u32, u32),
        at: DateTime<Utc>,
    ) {
        match self.files.iter_mut().find(|file| file.path == path) {
            Some(file) => {
                if !file.by.contains(&by) {
                    file.by.push(by);
                }
                file.added += added;
                file.removed += removed;
                file.at = at;
            }
            None => self.files.push(Touched {
                path: path.to_owned(),
                by: vec![by],
                added,
                removed,
                at,
            }),
        }
    }
}
