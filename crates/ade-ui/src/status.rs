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

pub fn agent_line(session: &TaskSession) -> String {
    match session.agent {
        AgentKind::Acp => name_of(session).to_owned(),
        agent => agent_with_model(agent, session.model.as_deref()),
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

pub fn gate_label(status: GateStatus) -> &'static str {
    match status {
        GateStatus::NotRun => say::window::checks_not_run(),
        GateStatus::Running => say::window::checks_running(),
        GateStatus::Passed => say::window::checks_passed(),
        GateStatus::Failed => say::window::checks_did_not_pass(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
