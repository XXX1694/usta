mod about;
mod line;
mod models;
mod phone;

use ade_core::{AgentKind, SessionId, TaskSession};
use ade_terminal::Command;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use line::{copy_line, launch_line};

pub(crate) use about::is_an_agent;
pub use about::{About, From, SETUP_TAB};
pub use line::{Conversation, tab_line, told_to_the_lead};
pub use models::pinned_models;
pub use phone::{NightPhone, PHONE_IS_OFF};

pub const CLAUDE: &str = "claude";
const GOES_ON_BY_ITSELF: &str = "autoContinueAtUsageLimit";
pub const CODEX: &str = "codex";
pub const OF_THE_SESSION: &str = "usta-names-the-session-here";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolKit {
    pub config: String,
    pub allowed: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    pub shell: String,
    pub claude: String,
    #[serde(default)]
    pub status_line: Option<String>,
    #[serde(default)]
    pub tools: Option<ToolKit>,
    #[serde(default)]
    pub compact_at: Option<u32>,
    #[serde(default)]
    pub pins: Vec<(String, String)>,
}

impl ToolKit {
    fn flags(&self, session: SessionId) -> String {
        let config = self.config.replace(OF_THE_SESSION, &session.to_string());
        let (config, allowed) = (ade_bridge::quote(&config), ade_bridge::quote(&self.allowed));
        format!(" --mcp-config {config} --allowedTools {allowed}")
    }
}

impl Kit {
    pub fn plain(shell: impl Into<String>) -> Self {
        Self {
            shell: shell.into(),
            claude: CLAUDE.to_owned(),
            status_line: None,
            tools: None,
            compact_at: None,
            pins: Vec::new(),
        }
    }

    pub fn for_the_queue(&self) -> Self {
        let settings = self.status_line.as_deref().unwrap_or("{}");
        let mut settings: Map<String, Value> = serde_json::from_str(settings).unwrap_or_default();
        for off in [GOES_ON_BY_ITSELF, ade_bridge::NO_HOOKS_AT_ALL] {
            settings.insert(off.to_owned(), Value::Bool(false));
        }
        Self {
            status_line: Some(Value::Object(settings).to_string()),
            ..self.clone()
        }
    }

    fn flags(&self, session: &TaskSession) -> String {
        let mut flags = phone::flag(session);
        if let Some(tools) = &self.tools {
            flags.push_str(&tools.flags(session.id));
        }
        if let Some(tokens) = self.compact_at {
            flags.push_str(&format!(" --autocompact {tokens}"));
        }
        if let Some(settings) = phone::settings(session, self.status_line.as_deref()) {
            flags.push_str(&format!(" --settings {}", ade_bridge::quote(&settings)));
        }
        flags
    }

    fn claude(&self, session: &TaskSession, conversation: Conversation<'_>) -> Command {
        let line = launch_line(&self.claude, session, conversation);
        Command::in_login_shell(self.shell.as_str(), line + &self.flags(session))
    }

    pub fn starts(&self, session: &TaskSession) -> Command {
        match session.agent {
            AgentKind::Shell | AgentKind::Acp => Command::login_shell(self.shell.as_str()),
            AgentKind::Codex => {
                Command::in_login_shell(self.shell.as_str(), format!("exec {CODEX}"))
            }
            AgentKind::Claude => self.claude(session, Conversation::New),
        }
    }

    pub fn resumes(&self, session: &TaskSession, conversation: &str) -> Option<Command> {
        let known = Conversation::Known(conversation);
        is_conversation_id(conversation).then(|| self.claude(session, known))
    }
}

pub fn copy_of_a_talk(
    shell: &str,
    claude: &str,
    (from, to): (&str, &str),
    until: Option<&str>,
) -> Option<Command> {
    let ids = [Some(from), Some(to), until];
    let are_ids = ids.into_iter().flatten().all(is_conversation_id);
    are_ids.then(|| Command::in_login_shell(shell, copy_line(claude, from, to, until)))
}

fn is_conversation_id(text: &str) -> bool {
    (8..=64).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_of_a_talk_leaves_the_goal_and_takes_only_ids() {
        let (from, to) = ("6020c294-1a2b-4c3d-8e9f-001122334455", "7131d3a5-2b3c");
        let copy = |until: Option<&str>| copy_of_a_talk("/bin/zsh", CLAUDE, (from, to), until);
        assert_eq!(
            copy(None).unwrap().args[3],
            format!(
                "exec claude -p '/goal clear' --resume {from} --fork-session --session-id {to} \
                 --output-format json"
            )
        );
        let cut = copy(Some("bc09e781-f597")).unwrap();
        assert!(cut.args[3].contains(" --resume-session-at bc09e781-f597 "));
        assert_eq!(copy(Some("x; rm -rf ~")), None);
        assert_eq!(
            copy_of_a_talk("/bin/zsh", CLAUDE, ("$(id)", to), None),
            None
        );
    }

    #[test]
    fn a_kit_kept_for_the_night_starts_each_session_with_its_own_tools() {
        let kit = Kit {
            tools: Some(ToolKit {
                config: format!("{{\"args\":[\"--session\",\"{OF_THE_SESSION}\"]}}"),
                allowed: "mcp__usta__*".to_owned(),
            }),
            status_line: Some("{\"statusLine\":{}}".to_owned()),
            compact_at: Some(90),
            ..Kit::plain("/bin/zsh")
        };
        let written = serde_json::to_string(&kit).unwrap();
        let read: Kit = serde_json::from_str(&written).unwrap();
        assert_eq!(read, kit);
        let session = TaskSession::new("Fix the cart", "", "/work/shop");
        let line = &read.starts(&session).args[3];
        assert_eq!(
            *line,
            format!(
                "exec claude --permission-mode auto --mcp-config \
                 '{{\"args\":[\"--session\",\"{}\"]}}' --allowedTools 'mcp__usta__*' \
                 --autocompact 90 --settings '{{\"statusLine\":{{}}}}'",
                session.id
            )
        );
        assert_eq!(read.resumes(&session, "x; rm -rf ~"), None);
        for kit in [read, Kit::plain("/bin/zsh")] {
            let line = &kit.for_the_queue().starts(&session).args[3];
            assert!(line.contains(r#""disableAllHooks":false"#), "{line}");
        }
    }
}
