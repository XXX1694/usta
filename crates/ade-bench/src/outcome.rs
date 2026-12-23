use ade_core::{GateStatus, TraceEvent, TracePayload};
use serde::{Deserialize, Serialize};

use crate::stream::Told;

const REFUSED: &str = "Not allowed";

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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub task: String,
    pub variant: String,
    pub repeat: u32,
    pub closed: bool,
    pub solved: bool,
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
