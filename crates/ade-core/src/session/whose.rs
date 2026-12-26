use serde::{Deserialize, Serialize};

use super::TaskSession;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    #[default]
    Claude,
    Codex,
    Shell,
    Acp,
}

impl AgentKind {
    pub fn label(self) -> &'static str {
        match self {
            AgentKind::Claude => "claude",
            AgentKind::Codex => "codex",
            AgentKind::Shell => "shell",
            AgentKind::Acp => "acp",
        }
    }
}

impl TaskSession {
    pub fn goes_by(&self) -> &str {
        match (&self.guest, self.agent) {
            (Some(guest), AgentKind::Acp) => &guest.id,
            _ => AgentKind::Claude.label(),
        }
    }
}
