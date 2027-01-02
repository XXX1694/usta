use std::path::PathBuf;

use ade_core::Effort;
use ade_core::deeds::Named;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::error::BridgeError;
use crate::loaded::LoadedRule;
use crate::mended::without_odd_fields;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Common {
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub transcript_path: Option<PathBuf>,
    #[serde(default)]
    pub cwd: Option<PathBuf>,
    #[serde(default)]
    pub scratchpad_dir: Option<PathBuf>,
    #[serde(default)]
    pub permission_mode: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub agent_id: Option<String>,
    #[serde(default)]
    pub agent_type: Option<String>,
    #[serde(default)]
    pub prompt_id: Option<String>,
    #[serde(default)]
    pub context_window: Option<ContextWindow>,
    #[serde(default, deserialize_with = "crate::effort::reported")]
    pub effort: Option<Effort>,
    #[serde(skip)]
    pub phone: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ContextWindow {
    #[serde(default)]
    pub context_window_size: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct ToolCall {
    #[serde(default)]
    pub tool_name: String,
    #[serde(default)]
    pub tool_input: Value,
    #[serde(default)]
    pub tool_use_id: Option<String>,
    #[serde(skip)]
    pub named: Option<Named>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct BackgroundTask {
    #[serde(default)]
    pub id: String,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub agent_type: String,
}

fn understood_tasks<'de, D: Deserializer<'de>>(source: D) -> Result<Vec<BackgroundTask>, D::Error> {
    let listed = Value::deserialize(source)?;
    Ok(listed
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|task| BackgroundTask::deserialize(task).ok())
        .collect())
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "hook_event_name")]
pub enum HookKind {
    SessionStart {
        #[serde(default)]
        source: String,
    },
    SessionEnd {
        #[serde(default)]
        reason: String,
    },
    UserPromptSubmit {
        #[serde(default)]
        prompt: String,
    },
    PreToolUse(ToolCall),
    PostToolUse {
        #[serde(default)]
        tool_name: String,
        #[serde(default)]
        tool_input: Value,
        #[serde(default)]
        tool_use_id: Option<String>,
        #[serde(default)]
        tool_response: Value,
        #[serde(default)]
        duration_ms: Option<u64>,
    },
    PostToolUseFailure {
        #[serde(default)]
        tool_name: String,
        #[serde(default)]
        tool_input: Value,
        #[serde(default)]
        tool_use_id: Option<String>,
        #[serde(default)]
        error: Value,
        #[serde(default)]
        is_interrupt: bool,
    },
    PermissionRequest {
        #[serde(default)]
        tool_name: String,
        #[serde(default)]
        tool_input: Value,
        #[serde(default)]
        permission_suggestions: Vec<Value>,
    },
    PermissionDenied(ToolCall),
    Notification {
        #[serde(default)]
        message: String,
        #[serde(default)]
        notification_type: String,
    },
    MessageDisplay {
        #[serde(default)]
        turn_id: String,
        #[serde(default)]
        message_id: String,
        #[serde(default)]
        index: u32,
        #[serde(default, rename = "final")]
        last: bool,
        #[serde(default)]
        delta: String,
    },
    Stop {
        #[serde(default)]
        last_assistant_message: Option<String>,
        #[serde(default)]
        stop_hook_active: bool,
        #[serde(default, deserialize_with = "understood_tasks")]
        background_tasks: Vec<BackgroundTask>,
    },
    StopFailure {
        #[serde(default)]
        error: Value,
        #[serde(default)]
        error_details: Value,
        #[serde(default)]
        last_assistant_message: Option<String>,
    },
    InstructionsLoaded(LoadedRule),
    SubagentStart,
    SubagentStop {
        #[serde(default)]
        agent_transcript_path: Option<PathBuf>,
        #[serde(default)]
        last_assistant_message: Option<String>,
    },
    TeammateIdle {
        #[serde(default)]
        teammate_name: String,
    },
    TaskCreated {
        #[serde(default)]
        task_id: Value,
        #[serde(default)]
        task_subject: String,
        #[serde(default)]
        task_description: String,
    },
    TaskCompleted {
        #[serde(default)]
        task_id: Value,
        #[serde(default)]
        task_subject: String,
    },
    PreCompact {
        #[serde(default)]
        trigger: String,
    },
    PostCompact,
    CwdChanged,
    Interrupt {
        #[serde(default)]
        reason: String,
    },
    PostToolBatch,
    #[serde(other)]
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookEvent {
    pub name: String,
    pub common: Common,
    pub kind: HookKind,
}

impl HookEvent {
    pub fn said(common: Common, kind: HookKind) -> Self {
        Self {
            name: String::new(),
            common,
            kind,
        }
    }

    pub fn parse(payload: Value) -> Result<Self, BridgeError> {
        let name = payload
            .get("hook_event_name")
            .and_then(Value::as_str)
            .ok_or_else(|| BridgeError::Malformed("hook_event_name is missing".to_owned()))?
            .to_owned();
        let (common, kind) = match Self::parts(&payload) {
            Ok(parts) => parts,
            Err(_) => Self::parts(&without_odd_fields(payload))?,
        };
        Ok(Self { name, common, kind })
    }

    fn parts(payload: &Value) -> Result<(Common, HookKind), BridgeError> {
        let malformed = |error: serde_json::Error| BridgeError::Malformed(error.to_string());
        let common = Common::deserialize(payload).map_err(malformed)?;
        let kind = HookKind::deserialize(payload).map_err(malformed)?;
        Ok((common, kind))
    }

    pub fn parse_text(text: &str) -> Result<Self, BridgeError> {
        let payload = serde_json::from_str(text)
            .map_err(|error| BridgeError::Malformed(error.to_string()))?;
        Self::parse(payload)
    }
}
