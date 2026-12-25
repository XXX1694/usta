use std::path::PathBuf;

use ade_core::{AgentKind, SessionId, TaskSession};
use ade_terminal::Command;
use serde::{Deserialize, Serialize};

use super::claude::{Conversation, launch_line, tab_line};

pub(super) const CLAUDE: &str = "claude";
const CODEX: &str = "exec codex";

#[derive(Clone, Copy, Debug)]
pub struct Host<'a> {
    pub shell: &'a str,
    pub claude: &'a str,
    pub settings: Option<&'a str>,
}

impl<'a> From<&'a str> for Host<'a> {
    fn from(shell: &'a str) -> Self {
        Self {
            shell,
            claude: CLAUDE,
            settings: None,
        }
    }
}

impl Host<'_> {
    fn flags(self) -> String {
        let quoted = self.settings.map(ade_bridge::quote);
        quoted.map_or_else(String::new, |told| format!(" --settings {told}"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    Shell,
    Claude,
    ClaudeContinue,
    Codex,
}

impl Preset {
    pub const ALL: [Preset; 4] = [
        Preset::Shell,
        Preset::Claude,
        Preset::ClaudeContinue,
        Preset::Codex,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Preset::Shell => "Shell",
            Preset::Claude => "Claude Code",
            Preset::ClaudeContinue => "Claude Code, last conversation",
            Preset::Codex => "Codex",
        }
    }

    pub fn tab_name(self) -> &'static str {
        match self {
            Preset::Shell => "Shell",
            Preset::Claude | Preset::ClaudeContinue => "Claude Code",
            Preset::Codex => "Codex",
        }
    }

    pub fn agent(self) -> AgentKind {
        match self {
            Preset::Shell => AgentKind::Shell,
            Preset::Claude | Preset::ClaudeContinue => AgentKind::Claude,
            Preset::Codex => AgentKind::Codex,
        }
    }

    pub fn command<'a>(self, host: impl Into<Host<'a>>, session: &TaskSession) -> Command {
        let Host { shell, claude, .. } = host.into();
        let line = match self {
            Preset::Shell => return Command::login_shell(shell),
            Preset::Claude => tab_line(claude, session, Conversation::New),
            Preset::ClaudeContinue => tab_line(claude, session, Conversation::Last),
            Preset::Codex => CODEX.to_owned(),
        };
        Command::in_login_shell(shell, line)
    }
}

pub fn agent_program(agent: AgentKind) -> Option<&'static str> {
    match agent {
        AgentKind::Claude => Some(CLAUDE),
        AgentKind::Codex => Some("codex"),
        AgentKind::Shell => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolServer {
    pub program: PathBuf,
    pub home: PathBuf,
}

impl ToolServer {
    fn flags(&self, session: SessionId, unasked: bool) -> String {
        let config = ade_mcp::registration(&self.program, &self.home, &session.to_string());
        let mut flags = format!(" --mcp-config {}", ade_bridge::quote(&config));
        let server = ade_mcp::catalog::SERVER;
        let allowed = if unasked {
            format!("mcp__{server}__*")
        } else {
            ade_mcp::drawing::allowed(server)
        };
        flags.push_str(" --allowedTools ");
        flags.push_str(&ade_bridge::quote(&allowed));
        flags
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Offer<'a> {
    pub server: &'a ToolServer,
    pub unasked: bool,
    pub compact_at: Option<u32>,
}

impl Offer<'_> {
    pub(super) fn flags(self, session: SessionId) -> String {
        let mut flags = self.server.flags(session, self.unasked);
        if let Some(tokens) = self.compact_at {
            flags.push_str(&format!(" --autocompact {tokens}"));
        }
        flags
    }
}

pub fn agent_command<'a>(
    host: impl Into<Host<'a>>,
    session: &TaskSession,
    tools: Option<Offer<'_>>,
) -> Command {
    let host = host.into();
    match session.agent {
        AgentKind::Shell => Command::login_shell(host.shell),
        AgentKind::Codex => Command::in_login_shell(host.shell, CODEX),
        AgentKind::Claude => {
            let line = launch_line(host.claude, session, Conversation::New, tools);
            Command::in_login_shell(host.shell, line + &host.flags())
        }
    }
}

pub fn resume_command<'a>(
    host: impl Into<Host<'a>>,
    session: &TaskSession,
    conversation: &str,
    tools: Option<Offer<'_>>,
) -> Option<Command> {
    let host = host.into();
    is_conversation_id(conversation).then(|| {
        let known = Conversation::Known(conversation);
        let line = launch_line(host.claude, session, known, tools);
        Command::in_login_shell(host.shell, line + &host.flags())
    })
}

fn is_conversation_id(text: &str) -> bool {
    (8..=64).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use ade_core::PermissionMode;

    use super::*;

    fn session(agent: AgentKind, mode: PermissionMode) -> TaskSession {
        let mut session = TaskSession::new("Fix the cart", "", "/work/shop");
        session.agent = agent;
        session.permission_mode = mode;
        session
    }

    fn claude(mode: PermissionMode) -> TaskSession {
        session(AgentKind::Claude, mode)
    }

    #[test]
    fn a_conversation_is_resumed_by_its_id_and_nothing_else() {
        let id = "6020c294-1a2b-4c3d-8e9f-001122334455";
        let asking = claude(PermissionMode::Default);
        let resumed = resume_command("/bin/zsh", &asking, id, None).unwrap();
        assert_eq!(
            resumed.display(),
            format!("/bin/zsh -l -i -c 'exec claude --permission-mode default --resume {id}'")
        );
        let planning = resume_command("/bin/zsh", &claude(PermissionMode::Plan), id, None).unwrap();
        assert!(
            planning
                .display()
                .ends_with(&format!("--permission-mode plan --resume {id}'"))
        );
        assert_eq!(
            resume_command("/bin/zsh", &asking, "x; rm -rf ~", None),
            None
        );
        assert_eq!(resume_command("/bin/zsh", &asking, "", None), None);
    }

    #[test]
    fn claude_that_the_shell_does_not_see_is_started_from_its_place() {
        let host = Host {
            shell: "/bin/zsh",
            claude: "/Users/someone/.local/bin/claude",
            settings: None,
        };
        let asking = claude(PermissionMode::Default);
        let start = "exec /Users/someone/.local/bin/claude ";
        let started = [
            agent_command(host, &asking, None),
            resume_command(host, &asking, "6020c294-1a2b", None).unwrap(),
            Preset::Claude.command(host, &asking),
            Preset::ClaudeContinue.command(host, &session(AgentKind::Shell, PermissionMode::Plan)),
        ];
        for command in started {
            assert!(command.args[3].starts_with(start), "{}", command.display());
        }
        let codex = session(AgentKind::Codex, PermissionMode::Default);
        assert_eq!(agent_command(host, &codex, None).args[3], CODEX);
    }

    #[test]
    fn an_agent_starts_through_the_login_shell_with_its_permission_mode() {
        let started = |agent, mode| agent_command("/bin/zsh", &session(agent, mode), None);
        assert_eq!(
            started(AgentKind::Claude, PermissionMode::Default).display(),
            "/bin/zsh -l -i -c 'exec claude --permission-mode default'"
        );
        assert_eq!(
            started(AgentKind::Claude, PermissionMode::Plan).display(),
            "/bin/zsh -l -i -c 'exec claude --permission-mode plan'"
        );
        let edits = started(AgentKind::Claude, PermissionMode::AcceptEdits);
        assert!(edits.display().ends_with("--permission-mode acceptEdits'"));
        let codex = started(AgentKind::Codex, PermissionMode::Auto);
        assert_eq!(codex.display(), "/bin/zsh -l -i -c 'exec codex'");
        let shell = started(AgentKind::Shell, PermissionMode::Plan);
        assert_eq!(shell.display(), "/bin/zsh -l");
    }

    #[test]
    fn claude_code_is_given_the_tool_server_of_its_own_session() {
        let tools = ToolServer {
            program: PathBuf::from("/opt/usta/ade-ui"),
            home: PathBuf::from("/data/o'neil"),
        };
        let asking = claude(PermissionMode::Default);
        let id = "6020c294-1a2b-4c3d-8e9f-001122334455";

        let asked = Offer {
            server: &tools,
            unasked: false,
            compact_at: None,
        };
        let started = agent_command("/bin/zsh", &asking, Some(asked));
        let resumed = resume_command("/bin/zsh", &asking, id, Some(asked)).unwrap();

        let line = &started.args[3];
        let config = ade_mcp::registration(&tools.program, &tools.home, &asking.id.to_string());
        assert!(config.contains(&format!("\"--session\",\"{}\"", asking.id)));
        assert!(config.contains("\"command\":\"/opt/usta/ade-ui\""));
        assert_eq!(
            *line,
            format!(
                "exec claude --permission-mode default --mcp-config '{}' --allowedTools '{}'",
                config.replace('\'', "'\\''"),
                ade_mcp::drawing::allowed(ade_mcp::catalog::SERVER)
            )
        );
        assert!(line.contains("/data/o'\\''neil"));
        let through_a_shell = std::process::Command::new("/bin/sh")
            .args(["-c", &line.replacen("exec claude", "printf '%s\\n'", 1)])
            .output()
            .unwrap();
        let words = String::from_utf8(through_a_shell.stdout).unwrap();
        assert_eq!(words.lines().nth(3), Some(config.as_str()));
        assert!(resumed.args[3].starts_with(&format!(
            "exec claude --permission-mode default --resume {id} --mcp-config '"
        )));
        let codex = session(AgentKind::Codex, PermissionMode::Default);
        assert_eq!(
            agent_command("/bin/zsh", &codex, Some(asked)).args[3],
            "exec codex"
        );
    }

    #[test]
    fn a_session_that_starts_or_goes_on_is_given_its_status_line() {
        let host = Host {
            settings: Some(r#"{"statusLine":{}}"#),
            ..Host::from("/bin/zsh")
        };
        let (asking, id) = (claude(PermissionMode::Default), "6020c294-1a2b");
        let given = r#" --settings '{"statusLine":{}}'"#;
        for command in [
            agent_command(host, &asking, None),
            resume_command(host, &asking, id, None).unwrap(),
        ] {
            assert!(command.args[3].ends_with(given), "{}", command.display());
        }
        for tab in [Preset::Claude, Preset::ClaudeContinue] {
            let line = &tab.command(host, &asking).args[3];
            assert!(
                !line.contains("--settings"),
                "nobody listens to a tab: {line}"
            );
        }
        let codex = session(AgentKind::Codex, PermissionMode::Default);
        assert_eq!(agent_command(host, &codex, None).args[3], CODEX);
    }

    #[test]
    fn only_drawing_is_allowed_ahead_until_the_user_allows_the_device_tools() {
        let tools = ToolServer {
            program: PathBuf::from("/opt/usta/ade-ui"),
            home: PathBuf::from("/data/usta"),
        };
        let asking = claude(PermissionMode::Default);
        let offer = |unasked| Offer {
            server: &tools,
            unasked,
            compact_at: None,
        };

        let asked = agent_command("/bin/zsh", &asking, Some(offer(false)));
        let unasked = agent_command("/bin/zsh", &asking, Some(offer(true)));
        let resumed =
            resume_command("/bin/zsh", &asking, "6020c294-1a2b", Some(offer(true))).unwrap();

        let drawing = "mcp__usta__draw_diagram,mcp__usta__draw_chart,mcp__usta__draw_picture";
        assert!(asked.args[3].ends_with(&format!(" --allowedTools '{drawing}'")));
        assert!(unasked.args[3].ends_with(" --allowedTools 'mcp__usta__*'"));
        assert!(resumed.args[3].ends_with(" --allowedTools 'mcp__usta__*'"));
        let through_a_shell = std::process::Command::new("/bin/sh")
            .args([
                "-c",
                &unasked.args[3].replacen("exec claude", "printf '%s\\n'", 1),
            ])
            .current_dir("/")
            .output()
            .unwrap();
        let words = String::from_utf8(through_a_shell.stdout).unwrap();
        let words: Vec<&str> = words.lines().collect();
        assert_eq!(words[words.len() - 2..], ["--allowedTools", "mcp__usta__*"]);
    }

    #[test]
    fn presets_cover_a_plain_shell_and_both_agents() {
        let shell = session(AgentKind::Shell, PermissionMode::Default);
        let opened =
            |preset: Preset, session: &TaskSession| preset.command("/bin/zsh", session).display();
        assert_eq!(opened(Preset::Shell, &shell), "/bin/zsh -l");
        assert_eq!(
            opened(Preset::ClaudeContinue, &shell),
            "/bin/zsh -l -i -c 'exec claude --continue'"
        );
        assert_eq!(
            opened(Preset::Claude, &claude(PermissionMode::Plan)),
            "/bin/zsh -l -i -c 'exec claude --permission-mode plan'"
        );
        assert_eq!(
            opened(Preset::Codex, &shell),
            "/bin/zsh -l -i -c 'exec codex'"
        );
        assert_eq!(Preset::Codex.agent(), AgentKind::Codex);
        assert_eq!(agent_program(AgentKind::Claude), Some("claude"));
        assert_eq!(agent_program(AgentKind::Shell), None);
        assert_eq!(Preset::ClaudeContinue.tab_name(), "Claude Code");
    }
}
