use std::collections::BTreeMap;

use ade_core::{EventId, TraceEvent};

use crate::agent::Agent;

#[derive(Debug, Default)]
pub(super) struct Round {
    call: Option<String>,
    pub(super) handed_in: Option<TraceEvent>,
    pub(super) in_its_own_words: bool,
}

#[derive(Debug, Default)]
struct Listed {
    name: Option<String>,
    launched_by: Option<Agent>,
    under: Option<EventId>,
    rounds: Vec<Round>,
}

#[derive(Debug, Default)]
pub(super) struct Roster {
    listed: BTreeMap<String, Listed>,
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

    pub(super) fn under(&self, id: &str) -> Option<EventId> {
        self.listed.get(id)?.under
    }

    pub(super) fn begins(&mut self, id: &str, call: Option<&str>) {
        let rounds = &mut self.listed(id).rounds;
        let is_past = |last: &Round| {
            let is_told_now = call.is_some() && last.call.is_none();
            last.handed_in.is_some() && !is_told_now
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

    pub(super) fn round(&mut self, id: &str, call: Option<&str>) -> &mut Round {
        let rounds = &mut self.listed(id).rounds;
        let named = |round: &Round| call.is_some() && round.call.as_deref() == call;
        let at = rounds.iter().rposition(named).unwrap_or_else(|| {
            if rounds.is_empty() {
                rounds.push(Round::default());
            }
            rounds.len() - 1
        });
        &mut rounds[at]
    }

    pub(super) fn told_of(&mut self, id: &str, call: Option<&str>, late: bool) -> &mut Round {
        let rounds = self.listed(id).rounds.len();
        match rounds.checked_sub(2).filter(|_| late) {
            Some(before) => &mut self.listed(id).rounds[before],
            None => self.round(id, call),
        }
    }

    pub(super) fn owes_the_words_of_a_past_round(&self, id: &str) -> bool {
        let rounds = self.listed.get(id).map(|listed| listed.rounds.as_slice());
        let Some([.., before, last]) = rounds else {
            return false;
        };
        last.handed_in.is_none() && before.handed_in.is_some() && !before.in_its_own_words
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
        let mut named = self.listed.iter().rev();
        let named = named.find(|(_, listed)| listed.name.as_deref() == Some(to));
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

    fn row() -> TraceEvent {
        TraceEvent::new(
            SessionId::new(),
            Stage::Direct,
            "x",
            TraceKind::Subagent,
            "",
        )
    }

    #[test]
    fn a_late_note_belongs_to_the_round_its_call_began() {
        let mut roster = Roster::default();
        roster.begins(A, None);
        roster.begins(A, Some("toolu_launch"));
        assert!(!roster.went_on_since(A, Some("toolu_launch")));
        roster.round(A, None).handed_in = Some(row());
        roster.begins(A, Some("toolu_message"));
        roster.begins(A, None);
        assert!(roster.went_on_since(A, Some("toolu_launch")));
        assert!(!roster.went_on_since(A, Some("toolu_message")));
        assert!(roster.round(A, Some("toolu_launch")).handed_in.is_some());
        assert!(roster.round(A, Some("toolu_message")).handed_in.is_none());
        assert!(roster.round(A, Some("toolu_of_nobody")).handed_in.is_none());
    }

    #[test]
    fn an_agent_the_turn_waited_for_hands_in_before_its_launch_returns() {
        let mut roster = Roster::default();
        roster.begins(A, None);
        roster.round(A, None).handed_in = Some(row());
        roster.launched(A, &Agent::Main, None, Some("toolu_launch"));
        assert!(roster.round(A, Some("toolu_launch")).handed_in.is_some());
        assert!(!roster.went_on_since(A, Some("toolu_launch")));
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
