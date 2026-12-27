use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use ade_core::{EventId, Toll, TraceEvent, TracePayload};
use chrono::{DateTime, Utc};

use crate::agent::Agent;

const REPORTS_KEPT: usize = 64;

#[derive(Debug, Default)]
enum HandedIn {
    #[default]
    NotYet,
    Told(Arc<TraceEvent>),
    LongAgo(Box<Past>),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Past {
    pub(super) id: EventId,
    pub(super) started_at: DateTime<Utc>,
    pub(super) finished_at: Option<DateTime<Utc>>,
    pub(super) toll: Option<Toll>,
    pub(super) said: Option<String>,
}

impl Past {
    fn of(row: &TraceEvent) -> Self {
        let (said, toll) = match &row.payload {
            TracePayload::Report { text, toll, .. } => (text.clone(), *toll),
            TracePayload::Text { text } => (text.clone(), None),
            _ => (String::new(), None),
        };
        Self {
            id: row.id,
            started_at: row.started_at,
            finished_at: row.finished_at,
            toll,
            said: Some(said),
        }
    }

    fn without_its_words(row: &TraceEvent) -> Self {
        Self {
            said: None,
            ..Self::of(row)
        }
    }

    pub(super) fn takes_its_place(&self, row: TraceEvent) -> TraceEvent {
        row.with_id(self.id)
            .with_timestamps(self.started_at, self.finished_at)
    }
}

#[derive(Debug, Default)]
pub(super) struct Round {
    call: Option<String>,
    handed_in: HandedIn,
    pub(super) in_its_own_words: bool,
}

impl Round {
    pub(super) fn has_handed_in(&self) -> bool {
        !matches!(self.handed_in, HandedIn::NotYet)
    }

    pub(super) fn report(&self) -> Option<Past> {
        match &self.handed_in {
            HandedIn::NotYet => None,
            HandedIn::Told(row) => Some(Past::of(row)),
            HandedIn::LongAgo(past) => Some(Past::clone(past)),
        }
    }

    fn forget_the_words(&mut self) {
        if let HandedIn::Told(row) = &self.handed_in {
            self.handed_in = HandedIn::LongAgo(Box::new(Past::without_its_words(row)));
        }
    }
}

#[derive(Debug, Default)]
struct Listed {
    name: Option<String>,
    launched_by: Option<Agent>,
    under: Option<EventId>,
    rounds: Vec<Round>,
}

impl Listed {
    fn is_of_before(&self) -> bool {
        self.launched_by.is_none() && self.rounds.is_empty()
    }
}

#[derive(Debug, Default)]
pub(super) struct Roster {
    listed: BTreeMap<String, Listed>,
    reports: VecDeque<(String, usize)>,
}

impl Roster {
    fn listed(&mut self, id: &str) -> &mut Listed {
        self.listed.entry(id.to_owned()).or_default()
    }

    pub(super) fn launched(
        &mut self,
        id: &str,
        by: &Agent,
        name: Option<&str>,
        call: Option<&str>,
    ) {
        let listed = self.listed(id);
        listed.launched_by = Some(by.clone());
        listed.name = name.map(str::to_owned).or(listed.name.take());
        if listed.rounds.is_empty() {
            listed.rounds.push(Round::default());
        }
        listed.rounds[0].call = call.map(str::to_owned);
    }

    pub(super) fn stood_under(&mut self, id: &str, made_up: Option<EventId>) {
        let listed = self.listed(id);
        listed.under = made_up.or(listed.under);
    }

    pub(super) fn came_back(&mut self, id: &str, name: Option<&str>, made_up: Option<EventId>) {
        let earlier = self.listed.iter_mut().filter(|(other, _)| *other != id);
        for (_, listed) in earlier.filter(|(_, listed)| listed.is_of_before()) {
            if name.is_some() && listed.name.as_deref() == name {
                listed.name = None;
            }
        }
        let listed = self.listed(id);
        listed.name = listed.name.take().or(name.map(str::to_owned));
        listed.under = made_up.or(listed.under);
    }

    pub(super) fn under(&self, id: &str) -> Option<EventId> {
        self.listed.get(id)?.under
    }

    pub(super) fn begins(&mut self, id: &str, call: Option<&str>) {
        let rounds = &mut self.listed(id).rounds;
        let is_past = |last: &Round| {
            let is_told_now = call.is_some() && last.call.is_none();
            last.has_handed_in() && !is_told_now
        };
        if rounds.last().is_none_or(is_past) {
            rounds.push(Round::default());
        }
        if let Some(round) = rounds.last_mut()
            && round.call.is_none()
        {
            round.call = call.map(str::to_owned);
        }
    }

    fn place_of(&mut self, id: &str, call: Option<&str>) -> usize {
        let rounds = &mut self.listed(id).rounds;
        let named = |round: &Round| call.is_some() && round.call.as_deref() == call;
        rounds.iter().rposition(named).unwrap_or_else(|| {
            if rounds.is_empty() {
                rounds.push(Round::default());
            }
            rounds.len() - 1
        })
    }

    pub(super) fn round(&mut self, id: &str, call: Option<&str>) -> &mut Round {
        let at = self.place_of(id, call);
        &mut self.listed(id).rounds[at]
    }

    fn told_at(&mut self, id: &str, call: Option<&str>, late: bool) -> usize {
        let rounds = self.listed(id).rounds.len();
        let before = rounds.checked_sub(2).filter(|_| late);
        before.unwrap_or_else(|| self.place_of(id, call))
    }

    pub(super) fn told_of(&mut self, id: &str, call: Option<&str>, late: bool) -> &mut Round {
        let at = self.told_at(id, call, late);
        &mut self.listed(id).rounds[at]
    }

    pub(super) fn hands_in(&mut self, id: &str, row: Arc<TraceEvent>) {
        let at = self.place_of(id, None);
        self.keep_the_report(id, at, row);
    }

    pub(super) fn is_told(
        &mut self,
        id: &str,
        call: Option<&str>,
        late: bool,
        row: Arc<TraceEvent>,
    ) -> &mut Round {
        let at = self.told_at(id, call, late);
        self.keep_the_report(id, at, row);
        &mut self.listed(id).rounds[at]
    }

    fn keep_the_report(&mut self, id: &str, at: usize, row: Arc<TraceEvent>) {
        self.listed(id).rounds[at].handed_in = HandedIn::Told(row);
        self.reports.retain(|(of, round)| of != id || *round != at);
        self.reports.push_back((id.to_owned(), at));
        while self.reports.len() > REPORTS_KEPT {
            let Some((of, round)) = self.reports.pop_front() else {
                break;
            };
            let listed = self.listed.get_mut(&of);
            if let Some(past) = listed.and_then(|listed| listed.rounds.get_mut(round)) {
                past.forget_the_words();
            }
        }
    }

    pub(super) fn forget(&mut self, id: &str) {
        self.listed.remove(id);
        self.reports.retain(|(of, _)| of != id);
    }

    pub(super) fn strangers(&self, is_known: impl Fn(&str) -> bool) -> Vec<String> {
        let unknown = self.listed.keys().filter(|id| !is_known(id));
        unknown.cloned().collect()
    }

    pub(super) fn owes_the_words_of_a_past_round(&self, id: &str) -> bool {
        let rounds = self.listed.get(id).map(|listed| listed.rounds.as_slice());
        let Some([.., before, last]) = rounds else {
            return false;
        };
        !last.has_handed_in() && before.has_handed_in() && !before.in_its_own_words
    }

    pub(super) fn went_on_since(&self, id: &str, call: Option<&str>) -> bool {
        let Some(listed) = self.listed.get(id) else {
            return false;
        };
        let named = |round: &Round| call.is_some() && round.call.as_deref() == call;
        let place = listed.rounds.iter().rposition(named);
        place.is_some_and(|place| place + 1 < listed.rounds.len())
    }

    pub(super) fn found(&self, to: &str) -> Option<&str> {
        let to = to.trim_start_matches('@');
        if let Some((id, _)) = self.listed.get_key_value(to) {
            return Some(id);
        }
        let named = || {
            let all = self.listed.iter().rev();
            all.filter(|(_, listed)| listed.name.as_deref() == Some(to))
        };
        let of_now = named().find(|(_, listed)| !listed.is_of_before());
        let named = of_now.or_else(|| named().next());
        named.map(|(id, _)| id.as_str())
    }

    pub(super) fn name_of(&self, id: &str) -> Option<&str> {
        self.listed.get(id)?.name.as_deref()
    }

    pub(super) fn learn(&mut self, id: &str, name: &str) {
        if !name.is_empty() && name != id {
            self.listed(id).name = Some(name.to_owned());
        }
    }

    pub(super) fn launched_by<'a>(&'a self, by: &'a Agent) -> impl Iterator<Item = &'a str> {
        self.listed
            .iter()
            .filter(move |(_, listed)| listed.launched_by.as_ref() == Some(by))
            .map(|(id, _)| id.as_str())
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{SessionId, Stage, TraceKind};

    use super::*;

    const A: &str = "a0000000000000001";
    const B: &str = "a0000000000000002";

    fn row() -> Arc<TraceEvent> {
        Arc::new(TraceEvent::new(
            SessionId::new(),
            Stage::Direct,
            "x",
            TraceKind::Subagent,
            "",
        ))
    }

    #[test]
    fn only_the_latest_reports_are_known_by_heart() {
        let mut roster = Roster::default();
        let rows: Vec<Arc<TraceEvent>> = (0..500).map(|_| row()).collect();
        for (number, row) in rows.iter().enumerate() {
            let id = format!("a{number:016x}");
            roster.begins(&id, None);
            roster.hands_in(&id, Arc::clone(row));
            roster.hands_in(&id, Arc::clone(row));
        }
        let held = rows.iter().filter(|row| Arc::strong_count(row) > 1);
        assert_eq!(held.count(), REPORTS_KEPT);
        let (first, last) = (format!("a{:016x}", 0), format!("a{:016x}", 499));
        let known = roster.round(&last, None).report().unwrap();
        assert_eq!((known.id, known.said.as_deref()), (rows[499].id, Some("")));
        let known = roster.round(&first, None).report().unwrap();
        assert_eq!((known.id, known.said), (rows[0].id, None));
        roster.begins(&first, None);
        assert!(!roster.round(&first, None).has_handed_in(), "it went on");
    }

    #[test]
    fn a_late_note_belongs_to_the_round_its_call_began() {
        let mut roster = Roster::default();
        roster.begins(A, None);
        roster.begins(A, Some("toolu_launch"));
        assert!(!roster.went_on_since(A, Some("toolu_launch")));
        roster.hands_in(A, row());
        roster.begins(A, Some("toolu_message"));
        roster.begins(A, None);
        assert!(roster.went_on_since(A, Some("toolu_launch")));
        assert!(!roster.went_on_since(A, Some("toolu_message")));
        assert!(roster.round(A, Some("toolu_launch")).has_handed_in());
        assert!(!roster.round(A, Some("toolu_message")).has_handed_in());
        assert!(!roster.round(A, Some("toolu_of_nobody")).has_handed_in());
    }

    #[test]
    fn an_agent_the_turn_waited_for_hands_in_before_its_launch_returns() {
        let mut roster = Roster::default();
        roster.begins(A, None);
        roster.hands_in(A, row());
        roster.launched(A, &Agent::Main, None, Some("toolu_launch"));
        assert!(roster.round(A, Some("toolu_launch")).has_handed_in());
        assert!(!roster.went_on_since(A, Some("toolu_launch")));
    }

    #[test]
    fn a_name_of_now_is_found_before_the_same_name_of_an_earlier_life() {
        const NOW: &str = "a0000000000000000";
        let mut roster = Roster::default();
        roster.came_back(A, Some("docs"), None);
        roster.came_back(B, Some("docs"), None);
        assert_eq!(
            roster.found("docs"),
            Some(B),
            "the later of two from before"
        );
        assert_eq!(roster.name_of(A), None);
        assert_eq!(roster.found(A), Some(A), "its id still finds it");

        roster.launched(NOW, &Agent::Main, Some("docs"), None);
        assert_eq!(roster.found("docs"), Some(NOW));
        roster.came_back(B, Some("docs"), None);
        assert_eq!(roster.found("docs"), Some(NOW));
        assert_eq!(roster.name_of(NOW), Some("docs"));
    }

    #[test]
    fn an_agent_is_found_by_its_id_and_by_its_name() {
        let mut roster = Roster::default();
        roster.launched(A, &Agent::Main, Some("parser"), None);
        roster.launched(B, &Agent::Sub(A.to_owned()), None, None);
        roster.learn(B, B);
        assert_eq!(roster.name_of(B), None, "an id is no name");
        roster.learn(B, "docs");
        assert_eq!(roster.found("parser"), Some(A));
        assert_eq!(roster.found("@docs"), Some(B));
        assert_eq!(roster.found(B), Some(B));
        assert_eq!(roster.found("qa"), None);
        let outer = Agent::Sub(A.to_owned());
        let inner: Vec<&str> = roster.launched_by(&outer).collect();
        assert_eq!(inner, [B]);
    }
}
