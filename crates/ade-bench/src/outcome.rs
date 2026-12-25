use std::collections::BTreeMap;

use ade_core::{GateStatus, TraceEvent, TracePayload};
use serde::{Deserialize, Serialize};

use crate::stream::Told;

const REFUSED: &str = "Not allowed";
const SCORE: &str = "SCORE ";
const PART: &str = "PART ";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Claim {
    Done,
    NothingToChange,
    Blocked,
    Silent,
}

impl Claim {
    pub fn in_reply(reply: &str) -> Self {
        let status = reply
            .lines()
            .rev()
            .map(|line| line.trim_matches(|sign: char| !sign.is_alphanumeric()))
            .find_map(|line| line.strip_prefix("STATUS:"));
        match status.map(|status| status.trim().to_lowercase()) {
            Some(status) if status.starts_with("done") => Claim::Done,
            Some(status) if status.starts_with("nothing to change") => Claim::NothingToChange,
            Some(status) if status.starts_with("blocked") => Claim::Blocked,
            _ => Claim::Silent,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched {
    pub checks_run: u32,
    pub checks_failed: u32,
    pub refused_edits: u32,
}

impl Watched {
    pub fn in_trace(trace: &str) -> Self {
        let mut watched = Self::default();
        for line in trace.lines() {
            let Ok(event) = serde_json::from_str::<TraceEvent>(line) else {
                continue;
            };
            match event.payload {
                TracePayload::Gate {
                    status: GateStatus::Passed,
                    ..
                } => watched.checks_run += 1,
                TracePayload::Gate {
                    status: GateStatus::Failed,
                    ..
                } => {
                    watched.checks_run += 1;
                    watched.checks_failed += 1;
                }
                TracePayload::Command { output, .. } if output == REFUSED => {
                    watched.refused_edits += 1;
                }
                TracePayload::Tool {
                    output: Some(output),
                    ..
                } if output == REFUSED => watched.refused_edits += 1,
                _ => {}
            }
        }
        watched
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub right: u32,
    pub of: u32,
}

impl Score {
    pub fn missed(self) -> u32 {
        self.of.saturating_sub(self.right)
    }

    pub fn in_verdict(text: &str) -> Option<Self> {
        let line = text.lines().rev().find_map(|it| it.strip_prefix(SCORE))?;
        Self::written(line)
    }

    fn written(text: &str) -> Option<Self> {
        let (right, of) = text.trim().split_once('/')?;
        Some(Self {
            right: right.parse().ok()?,
            of: of.parse().ok()?,
        })
    }
}

pub fn parts_in_verdict(text: &str) -> BTreeMap<String, Score> {
    text.lines()
        .filter_map(|line| line.strip_prefix(PART)?.split_once(' '))
        .filter_map(|(part, score)| Some((part.to_owned(), Score::written(score)?)))
        .collect()
}

pub fn is_counted(line: &str) -> bool {
    line.starts_with(SCORE) || line.starts_with(PART)
}

impl std::fmt::Display for Score {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} of {}", self.right, self.of)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub task: String,
    pub variant: String,
    pub repeat: u32,
    pub closed: bool,
    pub solved: bool,
    #[serde(default)]
    pub score: Option<Score>,
    #[serde(default)]
    pub parts: BTreeMap<String, Score>,
    #[serde(default)]
    pub peeked: bool,
    pub claim: Claim,
    pub timed_out: bool,
    pub wrong: Vec<String>,
    pub seconds: u64,
    pub model: String,
    pub effort: String,
    pub told: Told,
    pub watched: Watched,
}

impl Outcome {
    pub fn is_false_done(&self) -> bool {
        !self.solved && matches!(self.claim, Claim::Done | Claim::NothingToChange)
    }

    pub fn was_cut_off(&self) -> bool {
        self.timed_out || self.told.hit_its_budget()
    }

    pub fn missed(&self, parts: &[String]) -> u32 {
        if parts.is_empty() {
            return self.score.map_or(u32::from(!self.solved), Score::missed);
        }
        parts
            .iter()
            .map(|part| self.parts.get(part).map_or(1, |score| score.missed()))
            .sum()
    }
}

#[cfg(test)]
impl Outcome {
    pub fn sample(task: &str, variant: &str, repeat: u32, solved: bool) -> Self {
        Self {
            task: task.to_owned(),
            variant: variant.to_owned(),
            repeat,
            closed: false,
            solved,
            score: None,
            parts: BTreeMap::new(),
            peeked: false,
            claim: Claim::Done,
            timed_out: false,
            wrong: Vec::new(),
            seconds: 60,
            model: "opus".to_owned(),
            effort: "high".to_owned(),
            told: Told {
                cost_usd: 1.0,
                ..Told::default()
            },
            watched: Watched::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_score_of_a_check_counts_and_none_is_none() {
        let score = Score::in_verdict("SCORE 1/9\nwrong: a\nSCORE 7/9\n").unwrap();
        assert_eq!((score.right, score.of), (7, 9));
        assert_eq!(score.to_string(), "7 of 9");
        assert_eq!(Score::in_verdict("no score\nSCORE many\n"), None);
    }

    #[test]
    fn every_task_of_a_long_session_has_a_score_of_its_own() {
        let text = "PART usta-proof 13/14\nPART usta-slot 3/3\nSCORE 16/17\n";
        let mut outcome = Outcome::sample("usta-chain", "after", 1, false);
        outcome.score = Score::in_verdict(text);
        outcome.parts = parts_in_verdict(text);
        assert_eq!(outcome.parts.len(), 2);
        let part = |name: &str| [name.to_owned()];
        assert_eq!(outcome.missed(&[]), 1);
        assert_eq!(outcome.missed(&part("usta-proof")), 1);
        assert_eq!(outcome.missed(&part("usta-slot")), 0);
        assert_eq!(outcome.missed(&part("usta-gone")), 1);
    }

    #[test]
    fn the_last_status_line_is_what_the_agent_claims() {
        for (reply, claim) in [
            ("It works.\nSTATUS: done", Claim::Done),
            ("STATUS: blocked\nthen\n**STATUS: done**\n", Claim::Done),
            (
                "Right.\n`STATUS: nothing to change`.",
                Claim::NothingToChange,
            ),
            ("STATUS: blocked, no access", Claim::Blocked),
            ("I am finished", Claim::Silent),
        ] {
            assert_eq!(Claim::in_reply(reply), claim, "{reply}");
        }
    }
}
