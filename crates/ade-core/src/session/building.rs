use chrono::{DateTime, Utc};

use super::{AgentKind, AgentStatus, DiffStat, GateStatus, PermissionMode, Stage, TaskSession};
use crate::guest::Guest;
use crate::ids::{ProjectId, SessionId};
use crate::model::Effort;
use crate::telemetry::SessionTask;

impl TaskSession {
    pub fn with_id(mut self, id: SessionId) -> Self {
        self.id = id;
        self
    }

    pub fn with_project(mut self, project_id: ProjectId) -> Self {
        self.project_id = Some(project_id);
        self
    }

    pub fn with_agent(mut self, agent: AgentKind) -> Self {
        self.agent = agent;
        self
    }

    pub fn with_guest(mut self, guest: Guest) -> Self {
        self.agent = AgentKind::Acp;
        self.guest = Some(guest);
        self
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    pub fn with_effort(mut self, effort: Effort) -> Self {
        self.effort = Some(effort);
        self
    }

    pub fn orchestrating(mut self, orchestrates: bool) -> Self {
        self.orchestrates = orchestrates;
        self
    }

    pub fn choosing_the_team_by_size(mut self, by_size: bool) -> Self {
        self.team_by_size = by_size;
        self
    }

    pub fn with_tasks(mut self, tasks: Vec<SessionTask>) -> Self {
        self.tasks = tasks;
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

    pub fn wanting_the_phone(mut self, wanted: Option<bool>) -> Self {
        self.phone.wanted = wanted;
        self
    }

    pub fn with_timestamps(mut self, created_at: DateTime<Utc>, updated_at: DateTime<Utc>) -> Self {
        self.created_at = created_at;
        self.updated_at = updated_at;
        self
    }
}
