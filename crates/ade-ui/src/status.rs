use ade_core::{AgentKind, AgentStatus, GateStatus};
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
        AgentStatus::Working => "Running",
        other => other.label(),
    }
}

pub fn agent_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::Shell => "Shell",
    }
}

pub fn gate_word(status: GateStatus) -> &'static str {
    match status {
        GateStatus::NotRun => "not run",
        GateStatus::Running => "running",
        GateStatus::Passed => "passed",
        GateStatus::Failed => "failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_use_the_inbox_wording() {
        assert_eq!(status_label(AgentStatus::Working), "Running");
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
}
