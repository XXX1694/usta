use ade_core::{AgentKind, Effort, Guest, ModelChoice, PermissionMode, Prefs, TaskSession};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    pub agent: AgentKind,
    pub guest: Option<Guest>,
    pub mode: PermissionMode,
    pub model: ModelChoice,
    pub effort: Effort,
    pub orchestrates: bool,
    pub team_by_size: bool,
}

impl From<Prefs> for Choices {
    fn from(prefs: Prefs) -> Self {
        Self {
            agent: AgentKind::Claude,
            guest: None,
            mode: prefs.default_mode,
            model: prefs.default_model,
            effort: prefs.default_effort,
            orchestrates: prefs.orchestrator,
            team_by_size: prefs.team_by_size,
        }
    }
}

impl Default for Choices {
    fn default() -> Self {
        Prefs::default().into()
    }
}

impl Choices {
    pub fn of(self, agent: AgentKind) -> Self {
        Self { agent, ..self }
    }

    pub fn for_a_guest(self, guest: Guest) -> Self {
        Self {
            agent: AgentKind::Acp,
            guest: Some(guest),
            ..self
        }
    }

    pub fn with_mode(self, mode: PermissionMode) -> Self {
        Self { mode, ..self }
    }

    pub(super) fn apply(self, session: TaskSession) -> TaskSession {
        let session = match self.guest {
            Some(guest) if self.agent == AgentKind::Acp => session.with_guest(guest),
            _ => session.with_agent(self.agent),
        };
        match self.agent {
            AgentKind::Claude => session
                .with_permission_mode(self.mode)
                .with_model(self.model.label())
                .with_effort(self.effort)
                .orchestrating(self.orchestrates)
                .choosing_the_team_by_size(self.team_by_size),
            AgentKind::Codex | AgentKind::Shell | AgentKind::Acp => {
                session.with_permission_mode(PermissionMode::Default)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(choices: Choices) -> TaskSession {
        choices.apply(TaskSession::new("New session", "", "/work/shop"))
    }

    #[test]
    fn a_new_claude_session_orchestrates_on_opus_with_high_effort() {
        let session = session(Choices::default());
        assert_eq!(session.agent, AgentKind::Claude);
        assert_eq!(session.model.as_deref(), Some("Opus"));
        assert_eq!(session.effort, Some(Effort::High));
        assert!(session.orchestrates);
    }

    #[test]
    fn what_was_chosen_in_settings_is_what_a_session_gets() {
        let session = session(Choices::from(Prefs {
            default_mode: PermissionMode::Plan,
            default_model: ModelChoice::Sonnet,
            default_effort: Effort::Max,
            orchestrator: false,
            ..Prefs::default()
        }));
        assert_eq!(session.permission_mode, PermissionMode::Plan);
        assert_eq!(session.model.as_deref(), Some("Sonnet"));
        assert_eq!(session.effort, Some(Effort::Max));
        assert!(!session.orchestrates);
    }

    #[test]
    fn another_agent_gets_nothing_that_belongs_to_claude() {
        for agent in [AgentKind::Codex, AgentKind::Shell] {
            let session = session(Choices::default().of(agent).with_mode(PermissionMode::Plan));
            assert_eq!(session.agent, agent);
            assert_eq!(session.permission_mode, PermissionMode::Default);
            assert_eq!((session.model, session.effort), (None, None));
            assert!(!session.orchestrates);
        }
    }
}
