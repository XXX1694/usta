use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::SessionId;
use crate::time;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Direct,
    Planner,
    Implementer,
    Gate,
    Reviewer,
    Qa,
}

impl Stage {
    pub const PIPELINE: [Stage; 5] = [
        Stage::Planner,
        Stage::Implementer,
        Stage::Gate,
        Stage::Reviewer,
        Stage::Qa,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Stage::Direct => "Direct",
            Stage::Planner => "Planner",
            Stage::Implementer => "Implementer",
            Stage::Gate => "Gate",
            Stage::Reviewer => "Reviewer",
            Stage::Qa => "QA",
        }
    }

    pub fn next(self) -> Option<Stage> {
        match self {
            Stage::Direct | Stage::Qa => None,
            Stage::Planner => Some(Stage::Implementer),
            Stage::Implementer => Some(Stage::Gate),
            Stage::Gate => Some(Stage::Reviewer),
            Stage::Reviewer => Some(Stage::Qa),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentStatus {
    #[default]
    Idle,
    Working,
    NeedsApproval,
    GateFailed,
    ReadyForReview,
    Paused,
    Done,
    Failed,
}

impl AgentStatus {
    pub fn label(self) -> &'static str {
        match self {
            AgentStatus::Idle => "Idle",
            AgentStatus::Working => "Working",
            AgentStatus::NeedsApproval => "Needs Approval",
            AgentStatus::GateFailed => "Gate Failed",
            AgentStatus::ReadyForReview => "Ready for Review",
            AgentStatus::Paused => "Paused",
            AgentStatus::Done => "Done",
            AgentStatus::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateStatus {
    #[default]
    NotRun,
    Running,
    Passed,
    Failed,
}

impl GateStatus {
    pub fn label(self) -> &'static str {
        match self {
            GateStatus::NotRun => "Not run",
            GateStatus::Running => "Running",
            GateStatus::Passed => "Passed",
            GateStatus::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionMode {
    #[default]
    Default,
    AcceptEdits,
    Plan,
    Auto,
}

impl PermissionMode {
    pub const ALL: [PermissionMode; 4] = [
        PermissionMode::Default,
        PermissionMode::AcceptEdits,
        PermissionMode::Plan,
        PermissionMode::Auto,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PermissionMode::Default => "Default",
            PermissionMode::AcceptEdits => "Accept Edits",
            PermissionMode::Plan => "Plan",
            PermissionMode::Auto => "Auto",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffStat {
    pub added: u32,
    pub removed: u32,
    pub files: u32,
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskSession {
    pub id: SessionId,
    pub title: String,
    pub prompt: String,
    pub project_root: PathBuf,
    pub branch: Option<String>,
    pub slot: Option<u8>,
    pub stage: Stage,
    pub agent_status: AgentStatus,
    pub gate_status: GateStatus,
    pub permission_mode: PermissionMode,
    pub diff: DiffStat,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TaskSession {
    pub fn new(
        title: impl Into<String>,
        prompt: impl Into<String>,
        project_root: impl Into<PathBuf>,
    ) -> Self {
        let created_at = time::now();
        Self {
            id: SessionId::new(),
            title: title.into(),
            prompt: prompt.into(),
            project_root: project_root.into(),
            branch: None,
            slot: None,
            stage: Stage::Direct,
            agent_status: AgentStatus::Idle,
            gate_status: GateStatus::NotRun,
            permission_mode: PermissionMode::Default,
            diff: DiffStat::default(),
            created_at,
            updated_at: created_at,
        }
    }

    pub fn with_id(mut self, id: SessionId) -> Self {
        self.id = id;
        self
    }

    pub fn with_branch(mut self, branch: impl Into<String>) -> Self {
        self.branch = Some(branch.into());
        self
    }

    pub fn with_slot(mut self, slot: u8) -> Self {
        self.slot = Some(slot);
        self
    }

    pub fn with_stage(mut self, stage: Stage) -> Self {
        self.stage = stage;
        self
    }

    pub fn with_agent_status(mut self, status: AgentStatus) -> Self {
        self.agent_status = status;
        self
    }

    pub fn with_gate_status(mut self, status: GateStatus) -> Self {
        self.gate_status = status;
        self
    }

    pub fn with_permission_mode(mut self, mode: PermissionMode) -> Self {
        self.permission_mode = mode;
        self
    }

    pub fn with_diff(mut self, diff: DiffStat) -> Self {
        self.diff = diff;
        self
    }

    pub fn with_timestamps(mut self, created_at: DateTime<Utc>, updated_at: DateTime<Utc>) -> Self {
        self.created_at = created_at;
        self.updated_at = updated_at;
        self
    }

    pub fn touch(&mut self) {
        self.updated_at = time::now();
    }
}
