use chrono::{DateTime, Utc};

use crate::checkpoint::{Checkpoint, Moment};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Agent,
    Person,
    NotKnown,
}

impl Hand {
    #[must_use]
    pub fn among_others(self) -> Self {
        match self {
            Hand::Agent => Hand::Agent,
            Hand::Person | Hand::NotKnown => Hand::NotKnown,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub message: Checkpoint,
    pub hand: Hand,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub passed: Option<usize>,
    pub failed: Option<usize>,
}

fn in_order(states: &[Vec<Checkpoint>]) -> impl Iterator<Item = (usize, &Checkpoint)> {
    let numbered = states.iter().enumerate();
    numbered.flat_map(|(at, points)| points.iter().map(move |point| (at, point)))
}

fn whose(from: Moment, to: Option<Moment>) -> Hand {
    match (from, to) {
        (Moment::After | Moment::Saved, _) => Hand::Person,
        (Moment::Before | Moment::Again, Some(Moment::After)) => Hand::Agent,
        (Moment::Before | Moment::Again, _) => Hand::NotKnown,
    }
}

pub fn turns_between(states: &[Vec<Checkpoint>], good: usize, bad: usize) -> Vec<Turn> {
    let mut points = in_order(states).peekable();
    let mut message: Option<&Checkpoint> = None;
    let mut turns: Vec<Turn> = Vec::new();
    while let Some((at, point)) = points.next() {
        if point.moment == Moment::Before {
            message = Some(point);
        }
        let next = points.peek().copied();
        let (goes_to, moment) = match next {
            Some((next_at, next)) => (next_at, Some(next.moment)),
            None => (states.len() - 1, None),
        };
        if goes_to == at || at < good || goes_to > bad {
            continue;
        }
        let late = next.map(|(_, next)| next).filter(|next| next.late);
        let hand = match late {
            Some(_) => Hand::NotKnown,
            None => whose(point.moment, moment),
        };
        let Some(message) = late.or(message) else {
            continue;
        };
        let turn = Turn {
            message: message.clone(),
            hand,
        };
        if turns.last() != Some(&turn) {
            turns.push(turn);
        }
    }
    turns
}

pub fn told_by(states: &[Vec<Checkpoint>], records: &[(DateTime<Utc>, bool)]) -> Told {
    let mut told = Told::default();
    let mut before = None;
    for (at, point) in in_order(states) {
        let since = before.replace(point.taken_at);
        if point.moment != Moment::After {
            continue;
        }
        let in_time = |when: DateTime<Utc>| when <= point.taken_at && Some(when) > since;
        let last = records.iter().rfind(|(when, _)| in_time(*when));
        match last {
            Some((_, true)) => {
                told = Told {
                    passed: Some(at),
                    failed: None,
                }
            }
            Some((_, false)) if told.passed != Some(at) => {
                told.failed.get_or_insert(at);
            }
            _ => {}
        }
    }
    told
}
