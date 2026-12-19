use ade_core::{AgentKind, PermissionMode};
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

pub fn agent_command(shell: &str, agent: AgentKind, mode: PermissionMode) -> Command {
    match agent {
        AgentKind::Shell => Command::login_shell(shell),
        AgentKind::Codex => Command::in_login_shell(shell, "exec codex"),
        AgentKind::Claude => Command::in_login_shell(shell, claude_line(mode)),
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

pub fn resume_command(shell: &str, mode: PermissionMode, conversation: &str) -> Option<Command> {
    is_conversation_id(conversation).then(|| {
        Command::in_login_shell(
            shell,
            format!("{} --resume {conversation}", claude_line(mode)),
        )
    })
}

fn is_conversation_id(text: &str) -> bool {
    (8..=64).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

pub fn mode_steps(from: PermissionMode, to: PermissionMode) -> usize {
    let place = |mode| {
        PermissionMode::ALL
            .iter()
            .position(|known| *known == mode)
            .unwrap_or(0)
    };
    let cycle = PermissionMode::ALL.len();
    (place(to) + cycle - place(from)) % cycle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversation_is_resumed_by_its_id_and_nothing_else() {
        let id = "6020c294-1a2b-4c3d-8e9f-001122334455";
        let resumed = resume_command("/bin/zsh", PermissionMode::Default, id).unwrap();
        assert_eq!(
            resumed.display(),
            format!("/bin/zsh -l -i -c 'exec claude --permission-mode default --resume {id}'")
        );
        let planning = resume_command("/bin/zsh", PermissionMode::Plan, id).unwrap();
        assert!(
            planning
                .display()
                .ends_with(&format!("--permission-mode plan --resume {id}'"))
        );
        assert_eq!(
            resume_command("/bin/zsh", PermissionMode::Default, "x; rm -rf ~"),
            None
        );
        assert_eq!(
            resume_command("/bin/zsh", PermissionMode::Default, ""),
            None
        );
    }

    #[test]
    fn the_mode_cycle_follows_shift_tab_in_claude_code() {
        use PermissionMode::{AcceptEdits, Auto, Default, Plan};
        assert_eq!(mode_steps(Default, Default), 0);
        assert_eq!(mode_steps(Default, AcceptEdits), 1);
        assert_eq!(mode_steps(Default, Plan), 2);
        assert_eq!(mode_steps(Default, Auto), 3);
        assert_eq!(mode_steps(Plan, Default), 2);
        assert_eq!(mode_steps(Auto, Default), 1);
        assert_eq!(mode_steps(AcceptEdits, Default), 3);
    }

    #[test]
    fn an_agent_starts_through_the_login_shell_with_its_permission_mode() {
        let claude = agent_command("/bin/zsh", AgentKind::Claude, PermissionMode::Default);
        assert_eq!(
            claude.display(),
            "/bin/zsh -l -i -c 'exec claude --permission-mode default'"
        );
        let planning = agent_command("/bin/zsh", AgentKind::Claude, PermissionMode::Plan);
        assert_eq!(
            planning.display(),
            "/bin/zsh -l -i -c 'exec claude --permission-mode plan'"
        );
        let edits = agent_command("/bin/zsh", AgentKind::Claude, PermissionMode::AcceptEdits);
        assert!(edits.display().ends_with("--permission-mode acceptEdits'"));
        let codex = agent_command("/bin/zsh", AgentKind::Codex, PermissionMode::Auto);
        assert_eq!(codex.display(), "/bin/zsh -l -i -c 'exec codex'");
        let shell = agent_command("/bin/zsh", AgentKind::Shell, PermissionMode::Plan);
        assert_eq!(shell.display(), "/bin/zsh -l");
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
