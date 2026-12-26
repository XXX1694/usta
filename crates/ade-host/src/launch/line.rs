use ade_core::{AgentKind, ModelChoice, PermissionMode, TaskSession};

const ORCHESTRATOR: &str = include_str!("orchestrator.txt");
const BY_SIZE: &str = include_str!("by-size.txt");
const LEAVES_THE_GOAL: &str = "/goal clear";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conversation<'a> {
    New,
    Last,
    Known(&'a str),
}

impl Conversation<'_> {
    fn flags(self) -> String {
        match self {
            Conversation::New => String::new(),
            Conversation::Last => " --continue".to_owned(),
            Conversation::Known(id) => format!(" --resume {id}"),
        }
    }
}

pub(super) fn launch_line(
    claude: &str,
    session: &TaskSession,
    conversation: Conversation<'_>,
) -> String {
    let mut line = format!(
        "exec {claude} --permission-mode {}",
        mode_flag(session.permission_mode)
    );
    if let Some(model) = session.model.as_deref().and_then(ModelChoice::named) {
        line.push_str(" --model ");
        line.push_str(model.alias());
    }
    if let Some(effort) = session.effort {
        line.push_str(" --effort ");
        line.push_str(effort.level());
    }
    if session.orchestrates {
        line.push_str(" --append-system-prompt ");
        line.push_str(&ade_bridge::quote(instructions(session).trim()));
    }
    if let Some(stand_in) = stand_in(session) {
        line.push_str(" --fallback-model ");
        line.push_str(stand_in.alias());
    }
    line.push_str(&conversation.flags());
    line
}

pub(super) fn copy_line(claude: &str, from: &str, to: &str, until: Option<&str>) -> String {
    let mut line = format!(
        "exec {claude} -p '{LEAVES_THE_GOAL}' --resume {from} --fork-session --session-id {to}"
    );
    if let Some(until) = until {
        line.push_str(" --resume-session-at ");
        line.push_str(until);
    }
    line.push_str(" --output-format json");
    line
}

fn stand_in(session: &TaskSession) -> Option<ModelChoice> {
    ModelChoice::named(session.model.as_deref()?)?.stands_in()
}

fn instructions(session: &TaskSession) -> &'static str {
    told_to_the_lead(session.team_by_size)
}

pub fn told_to_the_lead(by_size: bool) -> &'static str {
    match by_size {
        true => BY_SIZE,
        false => ORCHESTRATOR,
    }
}

pub fn tab_line(claude: &str, session: &TaskSession, conversation: Conversation<'_>) -> String {
    match session.agent {
        AgentKind::Claude => launch_line(claude, session, conversation),
        AgentKind::Codex | AgentKind::Shell | AgentKind::Acp => {
            format!("exec {claude}{}", conversation.flags())
        }
    }
}

fn mode_flag(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Default => "default",
        PermissionMode::AcceptEdits => "acceptEdits",
        PermissionMode::Plan => "plan",
        PermissionMode::Auto => "auto",
    }
}

#[cfg(test)]
mod tests {
    use ade_core::Effort;

    use super::*;

    const ID: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

    fn session() -> TaskSession {
        TaskSession::new("Fix the cart", "", "/work/shop")
            .with_permission_mode(PermissionMode::Auto)
            .with_model("Opus")
            .with_effort(Effort::High)
    }

    fn line(session: &TaskSession, conversation: Conversation<'_>) -> String {
        launch_line("claude", session, conversation)
    }

    fn words(line: &str) -> Vec<String> {
        let printed = std::process::Command::new("/bin/sh")
            .args(["-c", &line.replacen("exec claude", "printf '%s\\0'", 1)])
            .output()
            .unwrap();
        String::from_utf8(printed.stdout)
            .unwrap()
            .trim_end_matches('\0')
            .split('\0')
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn a_new_session_names_its_model_and_effort() {
        let line = line(&session(), Conversation::New);
        assert_eq!(
            line,
            "exec claude --permission-mode auto --model opus --effort high --fallback-model sonnet"
        );
    }

    #[test]
    fn a_resumed_conversation_is_told_everything_again() {
        let resumed = session().orchestrating(true);
        let words = words(&line(&resumed, Conversation::Known(ID)));
        assert_eq!(
            words[..7],
            [
                "--permission-mode",
                "auto",
                "--model",
                "opus",
                "--effort",
                "high",
                "--append-system-prompt",
            ]
        );
        assert_eq!(words[7], ORCHESTRATOR.trim());
        assert_eq!(words[8..], ["--fallback-model", "sonnet", "--resume", ID]);
    }

    #[test]
    fn the_last_conversation_is_continued_with_the_same_settings() {
        assert!(
            line(&session(), Conversation::Last)
                .ends_with(" --effort high --fallback-model sonnet --continue")
        );
    }

    #[test]
    fn a_claude_tab_works_like_the_session_it_belongs_to() {
        let orchestrating = session().orchestrating(true);
        assert_eq!(
            tab_line("claude", &orchestrating, Conversation::New),
            line(&orchestrating, Conversation::New)
        );
        let shell = TaskSession::new("Notes", "", "/work/shop").with_agent(AgentKind::Shell);
        assert_eq!(tab_line("claude", &shell, Conversation::New), "exec claude");
        assert_eq!(
            tab_line("claude", &shell, Conversation::Last),
            "exec claude --continue"
        );
    }

    #[test]
    fn the_model_in_use_is_the_one_named() {
        for (reported, alias) in [
            ("Sonnet 5.6", "sonnet"),
            ("claude-haiku-5-5", "haiku"),
            ("claude-opus-4-6[1m]", "opus"),
            ("Fable", "fable"),
        ] {
            let line = line(&session().with_model(reported), Conversation::Known(ID));
            assert!(line.contains(&format!(" --model {alias} ")), "{line}");
        }
    }

    #[test]
    fn what_is_not_known_is_left_to_claude_code() {
        let mut stored = session();
        stored.model = Some("some-gateway-model".to_owned());
        stored.effort = None;
        assert_eq!(
            line(&stored, Conversation::Known(ID)),
            format!("exec claude --permission-mode auto --resume {ID}")
        );
        stored.model = None;
        assert_eq!(
            line(&stored, Conversation::New),
            "exec claude --permission-mode auto"
        );
    }

    #[test]
    fn a_busy_model_has_a_stand_in_and_the_smallest_has_none() {
        let line = |model: &str| line(&session().with_model(model), Conversation::New);
        assert!(line("Fable").ends_with(" --fallback-model opus"));
        assert!(!line("Haiku").contains("--fallback-model"));
    }

    #[test]
    fn a_session_that_chooses_its_team_by_size_is_told_so() {
        let by_size = session()
            .orchestrating(true)
            .choosing_the_team_by_size(true);
        let words = words(&line(&by_size, Conversation::New));
        assert_eq!(words[7], BY_SIZE.trim());
    }

    #[test]
    fn the_prompt_says_who_writes_the_code() {
        let prompt = ORCHESTRATOR.trim();
        assert!(prompt.starts_with("You orchestrate this session"));
        assert!(prompt.contains("Agent tool"));
        assert!(!line(&session(), Conversation::New).contains(prompt));
    }
}
