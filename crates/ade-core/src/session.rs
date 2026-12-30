mod building;
mod doing;
mod title;
mod whose;

pub use doing::Doing;
pub use title::title_of;
pub use whose::AgentKind;

use std::path::PathBuf;

use ade_words::{self as say, Tongue, said_in};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::fact::{self, Fact};
use crate::forge::PrId;
use crate::goal::GoalEnd;
use crate::guest::Guest;
use crate::ids::{ProjectId, SessionId};
use crate::model::Effort;
use crate::phone::OnThePhone;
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
            AgentStatus::Idle => say::labels::idle(),
            AgentStatus::Working => say::labels::working(),
            AgentStatus::NeedsYou => say::labels::needs_you(),
            AgentStatus::GateFailed => "Gate failed",
            AgentStatus::ReadyForReview => say::labels::ready(),
            AgentStatus::Done => say::labels::done(),
            AgentStatus::Failed => say::labels::failed(),
        }
    }

    pub fn is_ended(self) -> bool {
        matches!(self, AgentStatus::Done | AgentStatus::Failed)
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

    pub(crate) fn shown(label: &str) -> String {
        let written = |mode: &Self| said_in(Tongue::English, || mode.label()) == label;
        let mode = Self::ALL.into_iter().find(written);
        mode.map_or_else(|| label.to_owned(), |mode| mode.label().to_owned())
    }

    pub fn label(self) -> &'static str {
        match self {
            PermissionMode::Default => say::labels::mode_default(),
            PermissionMode::AcceptEdits => say::labels::mode_accept_edits(),
            PermissionMode::Plan => say::labels::mode_plan(),
            PermissionMode::Auto => say::labels::mode_auto(),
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "fact::if_known"
    )]
    pub activity_fact: Option<Fact>,
    #[serde(default)]
    pub activity_since: Option<DateTime<Utc>>,
    #[serde(default)]
    pub activity_note: Option<String>,
    #[serde(default)]
    pub attention: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "fact::if_known"
    )]
    pub attention_fact: Option<Fact>,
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
    pub pr: Option<PrId>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts_from: Option<DateTime<Utc>>,
    #[serde(default)]
    pub turn_started_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub rested_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub seen_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub waits_for_subagents: bool,
    #[serde(default)]
    pub commands_left_running: usize,
    #[serde(default)]
    pub given_title: Option<String>,
    #[serde(default)]
    pub titled_by_its_task: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strangers: Option<crate::strangers::Strangers>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest: Option<Guest>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign: Option<crate::worn::Worn>,
    #[serde(default, skip_serializing_if = "OnThePhone::is_nothing")]
    pub phone: OnThePhone,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_end: Option<GoalEnd>,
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
            activity_fact: None,
            activity_since: None,
            activity_note: None,
            attention: None,
            attention_fact: None,
            trouble: None,
            tasks: Vec::new(),
            context: None,
            plan: None,
            spent: None,
            pr: None,
            agent_session: None,
            transcript: None,
            agent_mode: None,
            heard_at: None,
            cleared_at: None,
            counts_from: None,
            turn_started_at: None,
            stopped_at: None,
            rested_at: None,
            seen_at: None,
            waits_for_subagents: false,
            commands_left_running: 0,
            given_title: None,
            titled_by_its_task: false,
            strangers: None,
            guest: None,
            archived: false,
            sign: None,
            phone: OnThePhone::default(),
            goal_end: None,
            created_at,
            updated_at: created_at,
        }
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

    pub fn steps_now(&self) -> Option<TaskProgress> {
        let is_current = self.tasks.iter().any(|task| task.is_current);
        is_current.then(|| self.task_progress())
    }

    pub fn main_agent_works(&self) -> bool {
        self.agent_status == AgentStatus::Working && !self.waits_for_subagents
    }

    pub fn asks_in_its_terminal(&self) -> bool {
        let told = self.trouble.as_ref().map(|trouble| trouble.cause.told());
        let asks = self.asking();
        self.agent == AgentKind::Claude
            && self.agent_status == AgentStatus::NeedsYou
            && self.attention.is_some()
            && !told.is_some_and(|told| asks.is_some_and(|asks| asks.is(&told)))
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

    pub fn waits_with(&mut self, task: &str) {
        if let Some(title) = title_of(task) {
            self.title = title;
            self.titled_by_its_task = true;
        }
    }

    pub fn keep_marks(&mut self, known: &TaskSession) {
        if let Some(given) = &known.given_title {
            self.rename(given.clone());
        }
        self.archived = known.archived && !self.is_active();
        self.seen_at = self.seen_at.max(known.seen_at);
        self.sign = known.sign.or(self.sign);
    }

    pub fn has_marks(&self) -> bool {
        self.given_title.is_some() || self.archived || self.seen_at.is_some() || self.sign.is_some()
    }

    pub fn touch(&mut self) {
        self.updated_at = time::now();
    }
}
