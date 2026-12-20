use std::path::PathBuf;

use ade_core::{AgentKind, PermissionMode, SessionId, TaskSession};
use ade_terminal::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
            Preset::ClaudeContinue => "Claude Code, continue the last conversation",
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

    pub fn command(self, shell: &str) -> Command {
        match self {
            Preset::Shell => Command::login_shell(shell),
            Preset::Claude => Command::in_login_shell(shell, "exec claude"),
            Preset::ClaudeContinue => Command::in_login_shell(shell, "exec claude --continue"),
            Preset::Codex => Command::in_login_shell(shell, "exec codex"),
        }
    }
}

pub fn agent_program(agent: AgentKind) -> Option<&'static str> {
    match agent {
        AgentKind::Claude => Some("claude"),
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
        if unasked {
            let every_tool = format!("mcp__{}__*", ade_mcp::catalog::SERVER);
            flags.push_str(" --allowedTools ");
            flags.push_str(&ade_bridge::quote(&every_tool));
        }
        flags
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Offer<'a> {
    pub server: &'a ToolServer,
    pub unasked: bool,
}

impl Offer<'_> {
    fn flags(self, session: SessionId) -> String {
        self.server.flags(session, self.unasked)
    }
}

pub fn agent_command(shell: &str, session: &TaskSession, tools: Option<Offer<'_>>) -> Command {
    match session.agent {
        AgentKind::Shell => Command::login_shell(shell),
        AgentKind::Codex => Command::in_login_shell(shell, "exec codex"),
        AgentKind::Claude => {
            let mut line = claude_line(session.permission_mode);
            line.extend(tools.map(|tools| tools.flags(session.id)));
            Command::in_login_shell(shell, line)
        }
    }
}

fn claude_line(mode: PermissionMode) -> String {
    let flag = match mode {
        PermissionMode::Default => "default",
        PermissionMode::AcceptEdits => "acceptEdits",
        PermissionMode::Plan => "plan",
        PermissionMode::Auto => "auto",
    };
    format!("exec claude --permission-mode {flag}")
}

pub fn resume_command(
    shell: &str,
    session: &TaskSession,
    conversation: &str,
    tools: Option<Offer<'_>>,
) -> Option<Command> {
    is_conversation_id(conversation).then(|| {
        let mut line = claude_line(session.permission_mode);
        line.push_str(" --resume ");
        line.push_str(conversation);
        line.extend(tools.map(|tools| tools.flags(session.id)));
        Command::in_login_shell(shell, line)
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
                "exec claude --permission-mode default --mcp-config '{}'",
                config.replace('\'', "'\\''")
            )
        );
        assert!(line.contains("/data/o'\\''neil"));
        let through_a_shell = std::process::Command::new("/bin/sh")
            .args(["-c", &line.replacen("exec claude", "printf '%s\\n'", 1)])
            .output()
            .unwrap();
        let words = String::from_utf8(through_a_shell.stdout).unwrap();
        assert_eq!(words.lines().last(), Some(config.as_str()));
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
    fn the_tools_are_allowed_ahead_only_when_the_user_chose_so() {
        let tools = ToolServer {
            program: PathBuf::from("/opt/usta/ade-ui"),
            home: PathBuf::from("/data/usta"),
        };
        let asking = claude(PermissionMode::Default);
        let offer = |unasked| Offer {
            server: &tools,
            unasked,
        };

        let asked = agent_command("/bin/zsh", &asking, Some(offer(false)));
        let unasked = agent_command("/bin/zsh", &asking, Some(offer(true)));
        let resumed =
            resume_command("/bin/zsh", &asking, "6020c294-1a2b", Some(offer(true))).unwrap();

        assert!(!asked.args[3].contains("--allowedTools"));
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
        assert_eq!(Preset::Shell.command("/bin/zsh").display(), "/bin/zsh -l");
        assert_eq!(
            Preset::ClaudeContinue.command("/bin/zsh").display(),
            "/bin/zsh -l -i -c 'exec claude --continue'"
        );
        assert_eq!(Preset::Codex.agent(), AgentKind::Codex);
        assert_eq!(agent_program(AgentKind::Claude), Some("claude"));
        assert_eq!(agent_program(AgentKind::Shell), None);
        assert_eq!(Preset::ClaudeContinue.tab_name(), "Claude Code");
    }
}
