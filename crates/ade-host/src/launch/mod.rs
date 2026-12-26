mod about;
mod line;
mod models;
mod phone;

use ade_bridge::Installer;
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
const A_BACKSLASH: &str = r"\\";
const THE_SAME_IN_FISH: &str = r"\u005c";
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

fn word_of(settings: &str) -> String {
    ade_bridge::quote(&settings.replace(A_BACKSLASH, THE_SAME_IN_FISH))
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

    pub fn for_the_queue(&self, hooks: &Installer) -> Self {
        let settings = self.status_line.as_deref().unwrap_or("{}");
        let mut settings: Map<String, Value> = serde_json::from_str(settings).unwrap_or_default();
        settings.insert(GOES_ON_BY_ITSELF.to_owned(), Value::Bool(false));
        hooks.guards(&mut settings);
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
            flags.push_str(&format!(" --settings {}", word_of(&settings)));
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
    use std::path::Path;
    use std::process::Command as Program;

    use ade_bridge::Forwarder;
    use ade_core::TerminalId;
    use ade_terminal::SpawnOptions;

    use super::*;
    use crate::frame::LONGEST_FROM_A_WINDOW;
    use crate::wire::{Spawn, ToHost};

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
    }

    fn installer(home: &str) -> Installer {
        Installer::new(Forwarder::at(Path::new(home)))
    }

    fn settings_as_read_by(shell: &str, line: &str) -> Value {
        let line = line.replacen("exec claude", "printf '%s\\0'", 1);
        let printed = Program::new(shell).args(["-c", &line]).output().unwrap();
        let printed = String::from_utf8(printed.stdout).unwrap();
        let mut words = printed.split('\0').skip_while(|word| *word != "--settings");
        serde_json::from_str(words.nth(1).unwrap()).unwrap()
    }

    #[test]
    fn a_night_agent_has_the_hooks_whatever_window_gave_the_kit() {
        let session = TaskSession::new("Fix the cart", "", "/work/shop");
        let hooks = installer("/data/usta");
        let older = Kit {
            status_line: Some(r#"{"statusLine":{"type":"command"}}"#.to_owned()),
            ..Kit::plain("/bin/zsh")
        };
        let mut file = Map::new();
        hooks.guards(&mut file);
        for kit in [older, Kit::plain("/bin/zsh")] {
            let command = kit.for_the_queue(&hooks).starts(&session);
            let given = settings_as_read_by("/bin/sh", &command.args[3]);
            assert_eq!(given["hooks"], file["hooks"]);
            assert_eq!(given["disableAllHooks"], false);
            assert_eq!(given["autoContinueAtUsageLimit"], false);
            assert_eq!(given["statusLine"].is_object(), kit.status_line.is_some());
        }
    }

    #[test]
    fn the_whole_line_passes_the_shells_and_the_host() {
        let session = TaskSession::new("Fix the cart", "", "/work/shop")
            .orchestrating(true)
            .wanting_the_phone(Some(false));
        let hooks = installer("/Users/o'neil/Application \"Support\"/back\\slash");
        let kit = Kit {
            status_line: Some(hooks.for_one_session()),
            ..Kit::plain("/bin/zsh")
        };
        let mut wanted: Value = serde_json::from_str(&hooks.for_one_session()).unwrap();
        wanted[PHONE_IS_OFF] = true.into();
        let command = kit.starts(&session);
        let line = &command.args[3];
        let (_, settings) = line.split_once(" --settings ").unwrap();
        assert!(
            !settings.replace(r"'\''", "").contains(r"\\"),
            "fish reads two backslashes in quotes as one: {settings}"
        );
        let shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
        for shell in shells.into_iter().filter(|shell| Path::new(shell).exists()) {
            assert_eq!(settings_as_read_by(shell, line), wanted, "{shell}");
        }
        assert!(line.len() < 24 * 1024, "{} bytes", line.len());

        let options = SpawnOptions::new(command.clone()).in_directory("/work/shop");
        let from = From::Agent(AgentKind::Claude, None);
        let spawn = Spawn::of(TerminalId::new(), Some(session.id), &options);
        let frame = ToHost::Spawn(spawn.about(from.about(&options)))
            .frame()
            .unwrap();
        assert!(frame.body.len() * 32 < LONGEST_FROM_A_WINDOW);
        let Some(ToHost::Spawn(read)) = ToHost::read(&frame).unwrap() else {
            panic!("a spawn is a spawn");
        };
        assert_eq!(read.args, command.args);
    }
}
