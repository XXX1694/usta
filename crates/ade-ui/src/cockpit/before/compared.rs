use std::sync::Arc;

use ade_board::{LaneState, Pair, RunState, Stands};
use ade_core::time;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookAt {
    pub run: String,
    pub lane: usize,
    pub step: usize,
}

#[derive(Clone, Debug)]
pub struct Judged {
    pub run: Arc<RunState>,
    pub pair: Pair,
    pub is_accepted: bool,
}

#[derive(Clone, Debug)]
pub struct Unseen {
    pub run: Arc<RunState>,
    pub lane: usize,
    pub step: usize,
    pub why: String,
}

#[derive(Clone, Debug)]
pub struct Comparison {
    pub judged: Vec<Judged>,
    pub unseen: Vec<Unseen>,
    pub at: DateTime<Utc>,
    newest: Arc<RunState>,
}

fn is_the_same_device(one: &LaneState, other: &LaneState) -> bool {
    one.platform == other.platform && one.name == other.name
}

impl Judged {
    pub fn is_open(&self) -> bool {
        !self.is_accepted && self.pair.stands != Stands::Same
    }

    pub fn at(&self) -> LookAt {
        LookAt {
            run: self.run.id.clone(),
            lane: self.pair.lane,
            step: self.pair.step,
        }
    }

    pub fn lane(&self) -> &LaneState {
        &self.run.lanes[self.pair.lane]
    }

    pub fn step(&self) -> &str {
        &self.run.steps[self.pair.step]
    }

    pub fn is_on_the_device_of(&self, other: &Self) -> bool {
        is_the_same_device(self.lane(), other.lane())
    }
}

impl Comparison {
    pub fn new(run: Arc<RunState>, pairs: Vec<Pair>) -> Self {
        let judged = pairs.into_iter().map(|pair| Judged {
            run: Arc::clone(&run),
            pair,
            is_accepted: false,
        });
        let judged = judged.collect();
        let mut unseen = Vec::new();
        for (lane, state) in run.lanes.iter().enumerate() {
            let steps = state.steps.iter().enumerate();
            unseen.extend(steps.filter_map(|(step, state)| {
                Some(Unseen {
                    run: Arc::clone(&run),
                    lane,
                    step,
                    why: state.no_look.clone()?,
                })
            }));
        }
        Self {
            judged,
            unseen,
            at: time::now(),
            newest: run,
        }
    }

    pub fn open(&self) -> impl Iterator<Item = &Judged> {
        self.judged.iter().filter(|judged| judged.is_open())
    }

    pub fn find(&self, at: &LookAt) -> Option<&Judged> {
        self.judged.iter().find(|judged| judged.at() == *at)
    }

    pub fn accept(&mut self, at: &LookAt) {
        let mut judged = self.judged.iter_mut();
        if let Some(judged) = judged.find(|judged| judged.at() == *at) {
            judged.is_accepted = true;
        }
    }

    pub fn has_many_scenarios(&self) -> bool {
        let mut judged = self.judged.iter().map(|judged| &judged.run.scenario);
        let first = judged.next();
        judged.any(|scenario| Some(scenario) != first)
    }

    #[must_use]
    pub fn followed_by(&self, mut newer: Self) -> Self {
        let again = Arc::clone(&newer.newest);
        let is_played_again = |run: &RunState, lane: usize| {
            let mut lanes = again.lanes.iter();
            run.scenario == again.scenario
                && lanes.any(|other| is_the_same_device(&run.lanes[lane], other))
        };
        let judged = self.judged.iter();
        let mut judged: Vec<Judged> = judged
            .filter(|it| !is_played_again(&it.run, it.pair.lane))
            .cloned()
            .collect();
        judged.append(&mut newer.judged);
        let unseen = self.unseen.iter();
        let mut unseen: Vec<Unseen> = unseen
            .filter(|it| !is_played_again(&it.run, it.lane))
            .cloned()
            .collect();
        unseen.append(&mut newer.unseen);
        Self {
            judged,
            unseen,
            ..newer
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_board::{Look, StepState};

    use super::*;

    fn played(id: &str, scenario: &str, devices: &[&str], stands: &Stands) -> Comparison {
        let step = |no_look: Option<&str>| StepState {
            no_look: no_look.map(str::to_owned),
            ..StepState::default()
        };
        let lanes = devices.iter().map(|name| LaneState {
            name: (*name).to_owned(),
            platform: "ios".to_owned(),
            steps: vec![step(None), step(Some("The run did not get there"))],
            ..LaneState::default()
        });
        let run = RunState {
            id: id.to_owned(),
            scenario: scenario.to_owned(),
            steps: vec!["The cart".to_owned(), "The receipt".to_owned()],
            lanes: lanes.collect(),
            ..RunState::default()
        };
        let pairs = (0..devices.len()).map(|lane| Pair {
            lane,
            step: 0,
            before: None,
            after: Look::default(),
            stands: stands.clone(),
        });
        Comparison::new(Arc::new(run), pairs.collect())
    }

    fn told(comparison: &Comparison) -> Vec<(&str, &str)> {
        let judged = comparison.judged.iter();
        judged
            .map(|it| (it.run.id.as_str(), it.lane().name.as_str()))
            .collect()
    }

    #[test]
    fn a_second_scenario_does_not_wipe_what_the_first_one_found() {
        let first = played("1", "Pay", &["One", "Two"], &Stands::First);
        let second = played("2", "Sign in", &["One"], &Stands::Same);
        let both = first.followed_by(second);
        assert_eq!(told(&both), [("1", "One"), ("1", "Two"), ("2", "One")]);
        assert_eq!(both.open().count(), 2);
        assert_eq!(both.unseen.len(), 3);
        assert!(both.has_many_scenarios());
    }

    #[test]
    fn the_same_scenario_played_again_replaces_only_its_own_device() {
        let first = played("1", "Pay", &["One", "Two"], &Stands::First);
        let again = first.followed_by(played("2", "Pay", &["Two"], &Stands::Same));
        assert_eq!(told(&again), [("1", "One"), ("2", "Two")]);
        assert_eq!(again.unseen.len(), 2);
        assert!(!again.has_many_scenarios());
        let mut none = played("3", "Pay", &["One", "Two"], &Stands::Same);
        none.judged.clear();
        let failed = again.followed_by(none);
        assert!(failed.judged.is_empty(), "the last run speaks");
    }

    #[test]
    fn a_look_is_accepted_by_its_run_its_device_and_its_step() {
        let first = played("1", "Pay", &["One", "Two"], &Stands::First);
        let mut known = first.followed_by(played("2", "Sign in", &["One"], &Stands::First));
        let at = known.judged[2].at();
        known.accept(&at);
        let open: Vec<LookAt> = known.open().map(Judged::at).collect();
        assert_eq!(open, [known.judged[0].at(), known.judged[1].at()]);
        assert!(known.find(&at).is_some_and(|it| it.is_accepted));
    }
}
