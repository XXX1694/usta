mod told;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::activity::DetailLevel;
use crate::asked::Asked;
use crate::fact::{self, Fact, Line};
use crate::ids::{ActivityId, EventId, HandoffId, SessionId};
use crate::letter::Delivery;
use crate::proof::Ended;
use crate::session::{GateStatus, Stage};
use crate::time;
use crate::toll::Toll;

const REFUSED_BY_CLAUDE: &str = "denied-";
const DONE_UNASKED: &str = "unasked-";

pub fn refused_by_claude(call: &str) -> String {
    format!("{REFUSED_BY_CLAUDE}{call}")
}

pub fn done_unasked(call: &str) -> String {
    format!("{DONE_UNASKED}{call}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceKind {
    StageTransition,
    Prompt,
    Message,
    Thought,
    ToolCall,
    FileEdit,
    Command,
    GateCheck,
    Permission,
    Handoff,
    DeviceAction,
    Usage,
    Error,
    Question,
    Subagent,
    Drawing,
    Letter,
}

impl TraceKind {
    pub fn default_level(self) -> DetailLevel {
        match self {
            TraceKind::Prompt => DetailLevel::Task,
            TraceKind::StageTransition
            | TraceKind::Message
            | TraceKind::GateCheck
            | TraceKind::Permission
            | TraceKind::Handoff
            | TraceKind::Error
            | TraceKind::Question
            | TraceKind::Subagent
            | TraceKind::Drawing
            | TraceKind::Letter => DetailLevel::Activity,
            TraceKind::Thought
            | TraceKind::ToolCall
            | TraceKind::FileEdit
            | TraceKind::Command
            | TraceKind::DeviceAction
            | TraceKind::Usage => DetailLevel::Raw,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TraceKind::StageTransition => "Stage",
            TraceKind::Prompt => "Prompt",
            TraceKind::Message => "Message",
            TraceKind::Thought => "Thought",
            TraceKind::ToolCall => "Tool",
            TraceKind::FileEdit => "Edit",
            TraceKind::Command => "Command",
            TraceKind::GateCheck => "Gate",
            TraceKind::Permission => "Permission",
            TraceKind::Handoff => "Handoff",
            TraceKind::DeviceAction => "Device",
            TraceKind::Usage => "Usage",
            TraceKind::Error => "Error",
            TraceKind::Question => "Question",
            TraceKind::Subagent => "Subagent",
            TraceKind::Drawing => "Drawing",
            TraceKind::Letter => "Letter",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    #[default]
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionDecision {
    AllowOnce,
    AllowAlways,
    AllowAcceptingEdits,
    AllowInAuto,
    Deny,
    Cancelled,
    NotAsked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionAnswer {
    Chosen { index: usize },
    Skipped,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TracePayload {
    #[default]
    None,
    Text {
        text: String,
    },
    Tool {
        tool: String,
        input: serde_json::Value,
        output: Option<String>,
        status: ToolStatus,
    },
    FileEdit {
        path: String,
        added: u32,
        removed: u32,
        diff: String,
    },
    Command {
        command: String,
        exit_code: Option<i32>,
        output: String,
    },
    Gate {
        check: String,
        command: String,
        status: GateStatus,
        output: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ended: Option<Ended>,
    },
    Permission {
        request_id: String,
        tool: String,
        detail: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asked: Option<Asked>,
        decision: Option<PermissionDecision>,
    },
    Usage {
        used_tokens: u64,
        context_window: u64,
    },
    Transition {
        from: Stage,
        to: Stage,
    },
    Handoff {
        handoff_id: HandoffId,
    },
    Device {
        platform: String,
        action: String,
        detail: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capture: Option<String>,
    },
    Json {
        value: serde_json::Value,
    },
    Question {
        request_id: String,
        question: String,
        options: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        about: Vec<String>,
        answer: Option<QuestionAnswer>,
    },
    Drawing {
        key: String,
        drawing: serde_json::Value,
    },
    Redrawn {
        drawing: EventId,
    },
    Letter {
        to: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        member: Option<EventId>,
        text: String,
        #[serde(default)]
        delivery: Delivery,
    },
    Report {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent: Option<String>,
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        under: Option<EventId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toll: Option<Toll>,
    },
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceEvent {
    pub id: EventId,
    pub session_id: SessionId,
    pub parent_id: Option<EventId>,
    #[serde(default)]
    pub activity_id: Option<ActivityId>,
    #[serde(default)]
    pub level: DetailLevel,
    pub stage: Stage,
    pub agent: String,
    #[serde(default)]
    pub agent_id: Option<String>,
    pub kind: TraceKind,
    pub summary: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "fact::if_known"
    )]
    pub fact: Option<Fact>,
    pub payload: TracePayload,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

pub const BOARD: &str = "board";

pub fn board_platform(run: &str) -> String {
    format!("{BOARD}:{run}")
}

impl TraceEvent {
    pub fn board_run(&self) -> Option<&str> {
        let TracePayload::Device { platform, .. } = &self.payload else {
            return None;
        };
        let (place, run) = platform.split_once(':')?;
        (place == BOARD && !run.is_empty()).then_some(run)
    }

    pub fn new(
        session_id: SessionId,
        stage: Stage,
        agent: impl Into<String>,
        kind: TraceKind,
        summary: impl Into<Line>,
    ) -> Self {
        let Line { text, fact } = summary.into();
        Self {
            id: EventId::new(),
            session_id,
            parent_id: None,
            activity_id: None,
            level: kind.default_level(),
            stage,
            agent: agent.into(),
            agent_id: None,
            kind,
            summary: text,
            fact,
            payload: TracePayload::None,
            started_at: time::now(),
            finished_at: None,
        }
    }

    pub fn with_id(mut self, id: EventId) -> Self {
        self.id = id;
        self
    }

    pub fn with_parent(mut self, parent_id: EventId) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    pub fn with_activity(mut self, activity_id: ActivityId) -> Self {
        self.activity_id = Some(activity_id);
        self
    }

    pub fn with_level(mut self, level: DetailLevel) -> Self {
        self.level = level;
        self
    }

    pub fn with_payload(mut self, payload: TracePayload) -> Self {
        self.payload = payload;
        self
    }

    pub fn with_summary(mut self, summary: impl Into<Line>) -> Self {
        self.says(summary);
        self
    }

    pub fn with_timestamps(
        mut self,
        started_at: DateTime<Utc>,
        finished_at: Option<DateTime<Utc>>,
    ) -> Self {
        self.started_at = started_at;
        self.finished_at = finished_at;
        self
    }

    pub fn finished(mut self) -> Self {
        self.finish();
        self
    }

    pub fn finish(&mut self) {
        self.finished_at = Some(time::now());
    }

    pub fn is_running(&self) -> bool {
        self.finished_at.is_none()
    }

    pub fn subagent(&self) -> Option<&str> {
        self.parent_id.map(|_| self.agent.as_str())
    }

    pub fn is_a_card(&self) -> bool {
        matches!(
            self.payload,
            TracePayload::Permission { .. } | TracePayload::Question { .. }
        )
    }

    pub fn awaits_user(&self) -> bool {
        matches!(
            self.payload,
            TracePayload::Permission { decision: None, .. }
                | TracePayload::Question { answer: None, .. }
        )
    }

    pub fn waits_in_terminal(&self) -> bool {
        match &self.payload {
            TracePayload::Permission {
                decision: None,
                asked: Some(asked),
                ..
            } => asked.in_terminal,
            TracePayload::Question {
                answer: None,
                options,
                ..
            } => options.is_empty(),
            _ => false,
        }
    }

    pub fn was_asked(&self) -> bool {
        match &self.payload {
            TracePayload::Permission { request_id, .. } => {
                let nobody_asked = [REFUSED_BY_CLAUDE, DONE_UNASKED];
                !nobody_asked.iter().any(|by| request_id.starts_with(by))
            }
            TracePayload::Question { .. } => true,
            _ => false,
        }
    }

    pub fn is_settled(&self) -> bool {
        !self.is_running() && !self.awaits_user()
    }

    pub fn settled(mut self) -> Self {
        match &mut self.payload {
            TracePayload::Permission {
                decision, asked, ..
            } if decision.is_none() => {
                *asked = None;
                *decision = Some(PermissionDecision::Cancelled);
            }
            TracePayload::Question { answer, .. } if answer.is_none() => {
                *answer = Some(QuestionAnswer::Skipped);
            }
            _ => {}
        }
        if self.is_running() {
            self.finish();
        }
        self
    }

    pub fn duration(&self) -> Option<TimeDelta> {
        self.finished_at
            .map(|finished_at| finished_at - self.started_at)
    }
}
