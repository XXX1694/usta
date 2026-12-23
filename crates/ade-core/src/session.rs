use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{ProjectId, SessionId};
use crate::model::Effort;
use crate::spent::Spent;
use crate::telemetry::{ContextUsage, PlanUsage, SessionTask, TaskProgress, TaskState};
use crate::time;
use crate::trouble::Trouble;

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
    NeedsYou,
    GateFailed,
    ReadyForReview,
    Done,
    Failed,
}

impl AgentStatus {
    pub fn label(self) -> &'static str {
        match self {
            AgentStatus::Idle => "Idle",
            AgentStatus::Working => "Working",
            AgentStatus::NeedsYou => "Needs you",
            AgentStatus::GateFailed => "Gate failed",
            AgentStatus::ReadyForReview => "Ready for review",
            AgentStatus::Done => "Done",
            AgentStatus::Failed => "Failed",
        }
    }

    pub fn is_ended(self) -> bool {
        matches!(self, AgentStatus::Done | AgentStatus::Failed)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    #[default]
    Claude,
    Codex,
    Shell,
}

impl AgentKind {
    pub fn label(self) -> &'static str {
        match self {
            AgentKind::Claude => "claude",
            AgentKind::Codex => "codex",
            AgentKind::Shell => "shell",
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
            PermissionMode::AcceptEdits => "Accept edits",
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
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    #[serde(default)]
    pub agent: AgentKind,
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
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<Effort>,
    #[serde(default)]
    pub orchestrates: bool,
    #[serde(default)]
    pub team_by_size: bool,
    #[serde(default)]
    pub activity: Option<String>,
    #[serde(default)]
    pub attention: Option<String>,
    #[serde(default)]
    pub trouble: Option<Trouble>,
    #[serde(default)]
    pub tasks: Vec<SessionTask>,
    #[serde(default)]
    pub context: Option<ContextUsage>,
    #[serde(default)]
    pub plan: Option<PlanUsage>,
    #[serde(default)]
    pub spent: Option<Spent>,
    #[serde(default)]
    pub agent_session: Option<String>,
    #[serde(default)]
    pub transcript: Option<PathBuf>,
    #[serde(default)]
    pub agent_mode: Option<PermissionMode>,
    #[serde(default)]
    pub heard_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub cleared_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub turn_started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub waits_for_subagents: bool,
    #[serde(default)]
    pub given_title: Option<String>,
    #[serde(default)]
    pub archived: bool,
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
            project_id: None,
            agent: AgentKind::Claude,
            title: title.into(),
            prompt: prompt.into(),
            project_root: project_root.into(),
            branch: None,
            slot: None,
            stage: Stage::Direct,
            agent_status: AgentStatus::Idle,
            gate_status: GateStatus::NotRun,
            permission_mode: PermissionMode::Auto,
            diff: DiffStat::default(),
            model: None,
            effort: None,
            orchestrates: false,
            team_by_size: false,
            activity: None,
            attention: None,
            trouble: None,
            tasks: Vec::new(),
            context: None,
            plan: None,
            spent: None,
            agent_session: None,
            transcript: None,
            agent_mode: None,
            heard_at: None,
            cleared_at: None,
            turn_started_at: None,
            waits_for_subagents: false,
            given_title: None,
            archived: false,
            created_at,
            updated_at: created_at,
        }
    }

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

    pub fn with_timestamps(mut self, created_at: DateTime<Utc>, updated_at: DateTime<Utc>) -> Self {
        self.created_at = created_at;
        self.updated_at = updated_at;
        self
    }

    pub fn task_progress(&self) -> TaskProgress {
        TaskProgress {
            done: self
                .tasks
                .iter()
                .filter(|task| task.state == TaskState::Done)
                .count(),
            total: self.tasks.len(),
        }
    }

    pub fn main_agent_works(&self) -> bool {
        self.agent_status == AgentStatus::Working && !self.waits_for_subagents
    }

    pub fn asks_in_its_terminal(&self) -> bool {
        let told = self.trouble.as_ref().map(|trouble| trouble.cause.brief());
        self.agent == AgentKind::Claude
            && self.agent_status == AgentStatus::NeedsYou
            && self.attention.is_some()
            && self.attention.as_deref() != told
    }

    pub fn waits_for_time(&self, now: DateTime<Utc>) -> bool {
        self.agent_status == AgentStatus::NeedsYou
            && self
                .trouble
                .as_ref()
                .is_some_and(|trouble| trouble.only_time_helps(now))
    }

    pub fn is_active(&self) -> bool {
        !self.agent_status.is_ended()
    }

    pub fn rename(&mut self, title: impl Into<String>) {
        let title = title.into();
        self.title.clone_from(&title);
        self.given_title = Some(title);
    }

    pub fn keep_marks(&mut self, known: &TaskSession) {
        if let Some(given) = &known.given_title {
            self.rename(given.clone());
        }
        self.archived = known.archived && !self.is_active();
    }

    pub fn touch(&mut self) {
        self.updated_at = time::now();
    }
}
