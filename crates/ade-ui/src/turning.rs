mod word;

pub use word::{Inks, Word};

use std::time::{Duration, Instant};

use crate::tokens::motion::{DONE_STANDS, ENDING_BARE, ENDING_COMES, ENDING_GOES, STANDS};
use ade_words as say;

pub const TURNS: Duration = ENDING_GOES
    .saturating_add(ENDING_BARE)
    .saturating_add(ENDING_COMES);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Rests,
    Does,
    Did,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Commit,
    Push,
    PushToGitHub,
    OpenPr,
    Get,
    Merge,
}

impl Deed {
    pub const COMMIT: Self = Self::Commit;
    pub const PUSH: Self = Self::Push;
    pub const OPEN_PR: Self = Self::OpenPr;
    pub const GET: Self = Self::Get;
    pub const MERGE: Self = Self::Merge;

    pub fn sending(to_github: bool) -> Self {
        match to_github {
            true => Self::PushToGitHub,
            false => Self::Push,
        }
    }

    pub fn word(self, stage: Stage) -> &'static str {
        match (stage, self) {
            (Stage::Rests, Self::Commit) => say::acts::commit(),
            (Stage::Rests, Self::Push) => say::acts::push(),
            (Stage::Rests, Self::PushToGitHub) => say::acts::push_to_github(),
            (Stage::Rests, Self::OpenPr) => say::acts::open_pr(),
            (Stage::Rests, Self::Get) => say::acts::get_them(),
            (Stage::Rests, Self::Merge) => say::acts::merge(),
            (Stage::Does, Self::Commit) => say::acts::committing(),
            (Stage::Does, Self::Get) => say::acts::getting(),
            (Stage::Does, Self::Merge) => say::acts::merging(),
            (Stage::Does, _) => say::acts::pushing(),
            (Stage::Did, Self::Commit) => say::acts::committed(),
            (Stage::Did, Self::Get) => say::acts::got_them(),
            (Stage::Did, Self::Merge) => say::acts::merged(),
            (Stage::Did, _) => say::acts::pushed(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    pub from: Stage,
    pub to: Stage,
    pub passed: Duration,
}

impl Turn {
    pub const RESTS: Self = Self::settled(Stage::Rests);

    pub const fn settled(stage: Stage) -> Self {
        Self {
            from: stage,
            to: stage,
            passed: TURNS,
        }
    }

    pub fn moves(self) -> bool {
        self.from != self.to && self.passed < TURNS
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct End {
    at: Instant,
    went_well: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    began: Instant,
    end: Option<End>,
}

impl Answer {
    pub fn begins(now: Instant) -> Self {
        Self {
            began: now,
            end: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.end.is_none()
    }

    pub fn ends(&mut self, went_well: bool, now: Instant) {
        let at = now.max(self.began + if went_well { STANDS } else { TURNS });
        self.end.get_or_insert(End { at, went_well });
    }

    pub fn did_at(&self) -> Option<Instant> {
        self.end.filter(|end| end.went_well).map(|end| end.at)
    }

    fn turns(&self) -> impl Iterator<Item = (Instant, Stage, Stage)> {
        let (did, rests) = match self.end {
            Some(End {
                at,
                went_well: true,
            }) => (Some(at), Some(at + TURNS + DONE_STANDS)),
            Some(End { at, .. }) => (None, Some(at)),
            None => (None, None),
        };
        let before = did.map_or(Stage::Does, |_| Stage::Did);
        let did = did.map(|at| (at, Stage::Does, Stage::Did));
        let rests = rests.map(|at| (at, before, Stage::Rests));
        std::iter::once((self.began, Stage::Rests, Stage::Does))
            .chain(did)
            .chain(rests)
    }

    pub fn turn(&self, now: Instant) -> Turn {
        let begun = self.turns().take_while(|(at, ..)| *at <= now);
        let last = begun.last();
        last.map_or(Turn::RESTS, |(at, from, to)| Turn {
            from,
            to,
            passed: now.saturating_duration_since(at),
        })
    }

    pub fn is_over(&self, now: Instant) -> bool {
        let turn = self.turn(now);
        self.end.is_some() && turn.to == Stage::Rests && !turn.moves()
    }

    pub fn turns_again_in(&self, now: Instant) -> Option<Duration> {
        let next = self.turns().map(|(at, ..)| at).find(|at| *at > now);
        let last = self.end.and_then(|_| self.turns().last());
        let over = last.map(|(at, ..)| at + TURNS).filter(|at| *at > now);
        Some(next.or(over)?.saturating_duration_since(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn millis(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn a_button_becomes_its_answer_and_rests() {
        let start = Instant::now();
        let mut answer = Answer::begins(start);
        let at = |answer: &Answer, after: u64| answer.turn(start + millis(after)).to;
        assert_eq!(at(&answer, 9_000), Stage::Does, "as long as it takes");
        assert_eq!(answer.turns_again_in(start), None);
        answer.ends(true, start + millis(900));
        assert_eq!(at(&answer, 899), Stage::Does);
        assert_eq!(at(&answer, 901), Stage::Did);
        assert_eq!(at(&answer, 1_749), Stage::Did, "whole, it stands for 0.6 s");
        assert_eq!(at(&answer, 1_751), Stage::Rests);
        assert!(!answer.is_over(start + millis(1_990)));
        assert!(answer.is_over(start + millis(2_001)));
    }

    #[test]
    fn what_is_done_at_once_is_still_read() {
        let start = Instant::now();
        let mut answer = Answer::begins(start);
        answer.ends(true, start + millis(30));
        assert_eq!(answer.turn(start + millis(400)).to, Stage::Does);
        assert_eq!(answer.turn(start + millis(501)).to, Stage::Did);
        answer.ends(false, start + millis(40));
        assert_eq!(answer.turn(start + millis(501)).to, Stage::Did, "one end");
    }

    #[test]
    fn a_failure_gives_the_button_back_and_claims_nothing() {
        let start = Instant::now();
        let mut answer = Answer::begins(start);
        answer.ends(false, start + millis(700));
        let turn = answer.turn(start + millis(701));
        assert_eq!((turn.from, turn.to), (Stage::Does, Stage::Rests));
        assert!(answer.is_over(start + millis(951)));
    }

    #[test]
    fn it_wakes_only_when_a_word_turns() {
        let start = Instant::now();
        let mut answer = Answer::begins(start);
        answer.ends(true, start);
        let mut now = start;
        let mut woken = Vec::new();
        while let Some(wait) = answer.turns_again_in(now) {
            now += wait;
            woken.push(answer.turn(now).to);
        }
        assert_eq!(woken, [Stage::Did, Stage::Rests, Stage::Rests]);
        assert!(answer.is_over(now));
    }
}
