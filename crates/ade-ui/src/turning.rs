mod word;

pub use word::{Inks, Word};

use std::time::{Duration, Instant};

use crate::tokens::motion::{ANSWER_STANDS, ENDING_BARE, ENDING_COMES, ENDING_GOES, STANDS};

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
pub struct Deed {
    pub rests: &'static str,
    pub does: &'static str,
    pub did: &'static str,
}

impl Deed {
    pub const COMMIT: Self = Self::called("Commit", "Committing", "Committed");
    pub const PUSH: Self = Self::called("Push", "Pushing", "Pushed");
    pub const PUSH_SOMEWHERE: Self = Self::called("Push…", "Pushing", "Pushed");
    pub const OPEN_PR: Self = Self::called("Open PR", "Pushing", "Pushed");
    pub const MERGE: Self = Self::called("Merge", "Merging", "Merged");

    pub const fn called(rests: &'static str, does: &'static str, did: &'static str) -> Self {
        Self { rests, does, did }
    }

    pub const fn word(self, stage: Stage) -> &'static str {
        match stage {
            Stage::Rests => self.rests,
            Stage::Does => self.does,
            Stage::Did => self.did,
        }
    }

    pub fn says_it_all(self, told: &str) -> bool {
        let Some(rest) = told.strip_prefix(self.did) else {
            return false;
        };
        let mut words = rest.trim_end_matches('.').split(' ').skip(1);
        while let Some(link) = words.next() {
            if !["as", "into"].contains(&link) || words.next().is_none() {
                return false;
            }
        }
        true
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

    fn turns(&self) -> impl Iterator<Item = (Instant, Stage, Stage)> {
        let (did, rests) = match self.end {
            Some(End {
                at,
                went_well: true,
            }) => (Some(at), Some(at + ANSWER_STANDS)),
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
        assert_eq!(at(&answer, 2_600), Stage::Rests);
        assert!(!answer.is_over(start + millis(2_600)));
        assert!(answer.is_over(start + millis(2_751)));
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

    #[test]
    fn a_note_is_left_out_only_when_the_word_says_it() {
        for (deed, told) in [
            (Deed::COMMIT, "Committed as 1a2b3c4"),
            (Deed::PUSH, "Pushed"),
            (Deed::MERGE, "Merged into main as 1a2b3c4."),
        ] {
            assert!(deed.says_it_all(told), "{told}");
        }
        for (deed, told) in [
            (
                Deed::COMMIT,
                "Committed as 1a2b3c4 without .env, it changed since you looked",
            ),
            (
                Deed::OPEN_PR,
                "Pushed. Open the pull request on your git host.",
            ),
            (
                Deed::MERGE,
                "main already has everything from this worktree.",
            ),
            (Deed::PUSH, "Changes discarded"),
        ] {
            assert!(!deed.says_it_all(told), "{told}");
        }
    }
}
