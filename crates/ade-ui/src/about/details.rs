use ade_bridge::readiness::{Account, ClaudeCode, Method, Readiness};
use ade_core::veil::scrubbed;
use ade_core::{Prefs, TaskSession};
use ade_words::{Tongue, said_in};
use gpui_kit::{App, Pixels, Size};

use crate::cockpit::Cockpit;
use crate::prefs;
use crate::status::status_label;
use crate::trouble::report::Versions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Group {
    pub name: &'static str,
    pub told: String,
    pub can_go: bool,
}

pub(super) struct Facts {
    account: &'static str,
    prefs: Prefs,
    projects: usize,
    connected: usize,
    sessions: Vec<&'static str>,
    in_worktrees: usize,
    troubles: Vec<String>,
    missed: u64,
    window: (u32, u32),
    is_still: bool,
}

fn account_of(readiness: &Readiness) -> &'static str {
    match (&readiness.claude, &readiness.account) {
        (ClaudeCode::Missing, _) => "Claude Code is missing",
        (ClaudeCode::Broken, _) => "Claude Code does not start",
        (ClaudeCode::Outdated(_), _) => "Claude Code is too old",
        (_, Account::SignedIn(Method::Subscription(_))) => "signed in with a plan",
        (_, Account::SignedIn(Method::LongLived)) => "signed in with a long-lived token",
        (_, Account::SignedIn(Method::ApiKey)) => "signed in with a key",
        (_, Account::SignedIn(Method::Cloud(_))) => "signed in through a cloud",
        (_, Account::SignedIn(Method::Gateway)) => "signed in through a gateway",
        (_, Account::SignedIn(Method::Other)) => "signed in",
        (_, Account::SignedOut) => "signed out",
        (_, Account::Expired) => "sign-in expired",
        (_, Account::Checking | Account::Unknown(_)) => "account not known",
    }
}

fn trouble_of(session: &TaskSession) -> Option<String> {
    let trouble = session.trouble.as_ref()?;
    let code = trouble.code.as_deref().map(scrubbed);
    let code = code.map(|code| format!(" ({code})")).unwrap_or_default();
    Some(format!("{}{code}", trouble.cause.brief()))
}

fn english(label: impl FnOnce() -> &'static str) -> &'static str {
    said_in(Tongue::English, label)
}

impl Facts {
    pub(super) fn of(cockpit: &Cockpit, window: Size<Pixels>, cx: &App) -> Self {
        let state = cockpit.state();
        let open: Vec<_> = state.active_sessions().collect();
        let of_projects = state
            .projects()
            .iter()
            .filter_map(|project| cockpit.fault_of_project(project.id));
        let mut troubles: Vec<String> = cockpit
            .fault_of_the_app(cx)
            .into_iter()
            .chain(of_projects)
            .map(|fault| fault.name.to_owned())
            .chain(
                state
                    .sessions()
                    .iter()
                    .filter_map(|known| trouble_of(known)),
            )
            .collect();
        troubles.sort();
        troubles.dedup();
        let mut sessions: Vec<&'static str> = open
            .iter()
            .map(|session| english(|| status_label(session.agent_status)))
            .collect();
        sessions.sort_unstable();
        Self {
            account: account_of(cockpit.readiness()),
            prefs: prefs::current(cx),
            projects: state.projects().len(),
            connected: cockpit.projects_with_hooks(),
            sessions,
            in_worktrees: open.iter().filter(|session| session.slot.is_some()).count(),
            troubles,
            missed: cockpit.skipped_events(),
            window: (
                f32::from(window.width) as u32,
                f32::from(window.height) as u32,
            ),
            is_still: cx.reduce_motion(),
        }
    }

    pub(super) fn groups(&self, versions: &Versions) -> Vec<Group> {
        let Prefs {
            default_model,
            default_effort,
            default_mode,
            orchestrator,
            ..
        } = &self.prefs;
        let on = |on: bool| if on { "on" } else { "off" };
        let account = format!("Account: {}", self.account);
        let settings = format!(
            "New sessions: {}, {}, {} · Orchestrator: {} · Reduce motion: {} · Window: {} × {}",
            default_model.label(),
            english(|| default_effort.label()),
            english(|| default_mode.label()),
            on(*orchestrator),
            on(self.is_still),
            self.window.0,
            self.window.1,
        );
        let sessions = format!(
            "Projects: {}, {} connected · Open sessions: {}",
            self.projects,
            self.connected,
            self.counted()
        );
        let missed = (self.missed > 0).then(|| format!("Missed updates: {}", self.missed));
        let trouble =
            (!self.troubles.is_empty()).then(|| format!("Trouble: {}", self.troubles.join("; ")));
        let troubles: Vec<String> = missed.into_iter().chain(trouble).collect();
        let versions = Group {
            name: "versions",
            told: versions.line().replace(", ", " · "),
            can_go: false,
        };
        let others = [
            ("account", account),
            ("settings", settings),
            ("sessions", sessions),
            ("troubles", troubles.join(" · ")),
        ];
        let others = others.into_iter().filter(|(_, told)| !told.is_empty());
        let others = others.map(|(name, told)| Group {
            name,
            told,
            can_go: true,
        });
        [versions].into_iter().chain(others).collect()
    }

    fn counted(&self) -> String {
        let kinds = self.sessions.chunk_by(|one, next| one == next);
        let kinds = kinds.map(|same| format!("{}: {}", same[0].to_lowercase(), same.len()));
        let apart = (self.in_worktrees > 0).then(|| format!("in worktrees: {}", self.in_worktrees));
        let kinds: Vec<String> = kinds.chain(apart).collect();
        match kinds.is_empty() {
            true => "none".to_owned(),
            false => kinds.join(", "),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_states_are_counted_in_plain_words() {
        let facts = Facts {
            account: "signed in with a plan",
            prefs: Prefs::default(),
            projects: 3,
            connected: 2,
            sessions: vec!["Idle", "Idle", "Working"],
            in_worktrees: 1,
            troubles: vec!["Plan limit used up (rate_limit)".to_owned()],
            missed: 0,
            window: (1440, 900),
            is_still: false,
        };
        let versions = Versions {
            usta: "0.2.0".to_owned(),
            build: Some("31".to_owned()),
            macos: Some("26.3".to_owned()),
            chip: Some("Apple M3 Pro".to_owned()),
            claude: Some("2.1.357".to_owned()),
        };
        let groups = facts.groups(&versions);
        let told: Vec<(&str, &str)> = groups
            .iter()
            .map(|group| (group.name, group.told.as_str()))
            .collect();
        assert_eq!(
            told,
            [
                (
                    "versions",
                    "Usta 0.2.0 (31) · macOS 26.3 on Apple M3 Pro · Claude Code 2.1.357"
                ),
                ("account", "Account: signed in with a plan"),
                (
                    "settings",
                    "New sessions: Opus, High, Auto · Orchestrator: on · Reduce motion: off · Window: 1440 × 900"
                ),
                (
                    "sessions",
                    "Projects: 3, 2 connected · Open sessions: idle: 2, working: 1, in worktrees: 1"
                ),
                ("troubles", "Trouble: Plan limit used up (rate_limit)"),
            ]
        );
        let kept: Vec<&str> = groups
            .iter()
            .filter(|group| !group.can_go)
            .map(|group| group.name)
            .collect();
        assert_eq!(
            kept,
            ["versions"],
            "a report without a version helps nobody"
        );
    }
}
