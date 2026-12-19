use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{HandoffId, SessionId};
use crate::session::{GateStatus, Stage};
use crate::time;

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateResult {
    pub check: String,
    pub command: String,
    pub status: GateStatus,
    pub exit_code: Option<i32>,
    pub output: String,
    pub duration_ms: u64,
}

impl GateResult {
    pub fn new(check: impl Into<String>, command: impl Into<String>, status: GateStatus) -> Self {
        Self {
            check: check.into(),
            command: command.into(),
            status,
            exit_code: None,
            output: String::new(),
            duration_ms: 0,
        }
    }

    pub fn with_exit_code(mut self, exit_code: i32) -> Self {
        self.exit_code = Some(exit_code);
        self
    }

    pub fn with_output(mut self, output: impl Into<String>) -> Self {
        self.output = output.into();
        self
    }

    pub fn with_duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    pub fn is_passed(&self) -> bool {
        self.status == GateStatus::Passed
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffPacket {
    pub id: HandoffId,
    pub session_id: SessionId,
    pub from_stage: Stage,
    pub to_stage: Stage,
    pub task_spec: String,
    pub subtasks: Vec<String>,
    pub diff: String,
    pub gate_results: Vec<GateResult>,
    pub skills: Vec<String>,
    pub notes: String,
    pub attempt: u32,
    pub created_at: DateTime<Utc>,
}

impl HandoffPacket {
    pub fn new(
        session_id: SessionId,
        from_stage: Stage,
        to_stage: Stage,
        task_spec: impl Into<String>,
    ) -> Self {
        Self {
            id: HandoffId::new(),
            session_id,
            from_stage,
            to_stage,
            task_spec: task_spec.into(),
            subtasks: Vec::new(),
            diff: String::new(),
            gate_results: Vec::new(),
            skills: Vec::new(),
            notes: String::new(),
            attempt: 1,
            created_at: time::now(),
        }
    }

    pub fn with_subtasks(mut self, subtasks: Vec<String>) -> Self {
        self.subtasks = subtasks;
        self
    }

    pub fn with_diff(mut self, diff: impl Into<String>) -> Self {
        self.diff = diff.into();
        self
    }

    pub fn with_gate_results(mut self, gate_results: Vec<GateResult>) -> Self {
        self.gate_results = gate_results;
        self
    }

    pub fn with_skills(mut self, skills: Vec<String>) -> Self {
        self.skills = skills;
        self
    }

    pub fn with_notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = notes.into();
        self
    }

    pub fn with_attempt(mut self, attempt: u32) -> Self {
        self.attempt = attempt;
        self
    }

    pub fn is_gate_passed(&self) -> bool {
        self.gate_results.iter().all(GateResult::is_passed)
    }

    pub fn render_prompt(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(
            text,
            "# Handoff: {} → {} (attempt {})",
            self.from_stage.label(),
            self.to_stage.label(),
            self.attempt
        );
        let _ = writeln!(text, "\n## Task\n\n{}", self.task_spec.trim());
        if !self.subtasks.is_empty() {
            let _ = writeln!(text, "\n## Subtasks\n");
            for (ix, subtask) in self.subtasks.iter().enumerate() {
                let _ = writeln!(text, "{}. {}", ix + 1, subtask.trim());
            }
        }
        if !self.skills.is_empty() {
            let _ = writeln!(text, "\n## Skills\n\n{}", self.skills.join(", "));
        }
        if !self.gate_results.is_empty() {
            let _ = writeln!(text, "\n## Gate results\n");
            for result in &self.gate_results {
                let _ = writeln!(
                    text,
                    "- {} (`{}`): {}",
                    result.check,
                    result.command,
                    result.status.label()
                );
                if !result.is_passed() && !result.output.trim().is_empty() {
                    let _ = writeln!(text, "\n```\n{}\n```", result.output.trim_end());
                }
            }
        }
        if !self.diff.trim().is_empty() {
            let _ = writeln!(text, "\n## Diff\n\n```diff\n{}\n```", self.diff.trim_end());
        }
        if !self.notes.trim().is_empty() {
            let _ = writeln!(text, "\n## Notes\n\n{}", self.notes.trim());
        }
        text
    }
}
