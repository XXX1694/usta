use ade_core::{AgentKind, AgentStatus, GateStatus, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Active,
    Positive,
    Caution,
    Critical,
}

impl Tone {
    pub fn color(self, cx: &App) -> Hsla {
        let theme = cx.theme();
        match self {
            Tone::Neutral => theme.muted_foreground,
            Tone::Active => theme.foreground,
            Tone::Positive => theme.success,
            Tone::Caution => theme.warning,
            Tone::Critical => theme.danger,
        }
    }
}

impl From<AgentStatus> for Tone {
    fn from(status: AgentStatus) -> Self {
        match status {
            AgentStatus::Idle | AgentStatus::Done => Tone::Neutral,
            AgentStatus::Working => Tone::Active,
            AgentStatus::NeedsYou => Tone::Caution,
            AgentStatus::GateFailed | AgentStatus::Failed => Tone::Critical,
            AgentStatus::ReadyForReview => Tone::Positive,
        }
    }
}

impl From<GateStatus> for Tone {
    fn from(status: GateStatus) -> Self {
        match status {
            GateStatus::NotRun => Tone::Neutral,
            GateStatus::Running => Tone::Active,
            GateStatus::Passed => Tone::Positive,
            GateStatus::Failed => Tone::Critical,
        }
    }
}

pub fn status_label(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::GateFailed => say::window::checks_failed(),
        other => other.label(),
    }
}

pub fn agent_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::Shell => say::window::shell(),
        AgentKind::Acp => "ACP",
    }
}

pub fn name_of(session: &TaskSession) -> &str {
    match &session.guest {
        Some(guest) if session.agent == AgentKind::Acp => &guest.name,
        _ => agent_name(session.agent),
    }
}

pub fn agent_with_model(agent: AgentKind, model: Option<&str>) -> String {
    let name = agent_name(agent);
    match model.map(str::trim) {
        Some(model) if !model.is_empty() && !name.eq_ignore_ascii_case(model) => {
            format!("{name} · {model}")
        }
        _ => name.to_owned(),
    }
}

const TESTS: [&str; 2] = ["tests", "test"];

pub fn gate_sign(status: GateStatus, cx: &App) -> (IconName, Option<Hsla>) {
    let theme = cx.theme();
    match status {
        GateStatus::NotRun | GateStatus::Running => (IconName::CircleDashed, None),
        GateStatus::Passed => (IconName::CircleCheck, Some(theme.success)),
        GateStatus::Failed => (IconName::CircleX, Some(theme.danger)),
    }
}

pub fn gate_word(status: GateStatus) -> &'static str {
    match status {
        GateStatus::NotRun => say::window::not_run(),
        GateStatus::Running => say::window::running(),
        GateStatus::Passed => say::window::passed(),
        GateStatus::Failed => say::window::failed(),
    }
}

pub fn gate_told(check: &str, status: GateStatus) -> Option<String> {
    let is_tests = TESTS.contains(&check);
    match status {
        GateStatus::NotRun | GateStatus::Running => None,
        GateStatus::Passed if is_tests => Some(say::window::tests_passed().to_owned()),
        GateStatus::Failed if is_tests => Some(say::window::tests_did_not_pass().to_owned()),
        GateStatus::Passed => Some(say::window::check_passed(check)),
        GateStatus::Failed => Some(say::window::check_did_not_pass(check)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_is_told_as_a_sentence_and_never_by_its_log() {
        let told = |check, status| gate_told(check, status).unwrap_or_default();
        assert_eq!(told("tests", GateStatus::Passed), "Tests passed");
        assert_eq!(told("tests", GateStatus::Failed), "Tests failed");
        assert_eq!(told("lint", GateStatus::Passed), "lint passed");
        assert_eq!(told("lint", GateStatus::Failed), "lint failed");
        assert_eq!(gate_told("tests", GateStatus::Running), None);
    }

    #[test]
    fn statuses_use_the_inbox_wording() {
        assert_eq!(status_label(AgentStatus::Working), "Working");
        assert_eq!(status_label(AgentStatus::GateFailed), "Checks failed");
        assert_eq!(status_label(AgentStatus::NeedsYou), "Needs you");
        assert_eq!(
            status_label(AgentStatus::ReadyForReview),
            "Ready for review"
        );
        assert_eq!(status_label(AgentStatus::Idle), "Idle");
        assert_eq!(agent_name(AgentKind::Claude), "Claude Code");
        assert_eq!(Tone::from(AgentStatus::NeedsYou), Tone::Caution);
        assert_eq!(Tone::from(GateStatus::Failed), Tone::Critical);
    }

    #[test]
    fn a_model_that_repeats_the_agent_name_is_not_shown_twice() {
        assert_eq!(agent_with_model(AgentKind::Codex, Some("codex")), "Codex");
        assert_eq!(agent_with_model(AgentKind::Codex, Some(" ")), "Codex");
        assert_eq!(agent_with_model(AgentKind::Codex, None), "Codex");
        assert_eq!(
            agent_with_model(AgentKind::Codex, Some("gpt-5.5")),
            "Codex · gpt-5.5"
        );
    }
}
