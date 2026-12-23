use std::sync::Arc;

use ade_core::{AgentStatus, GateStatus, ProjectId, SessionId, TaskSession, time};

use super::state::CockpitState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKey {
    Pinned,
    Active,
    Project(ProjectId),
    Other,
}

impl GroupKey {
    pub fn name(self) -> String {
        match self {
            Self::Pinned => PINNED.to_owned(),
            Self::Active => ACTIVE.to_owned(),
            Self::Other => OTHER.to_owned(),
            Self::Project(id) => id.to_string(),
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        match name {
            PINNED => Some(Self::Pinned),
            ACTIVE => Some(Self::Active),
            OTHER => Some(Self::Other),
            id => id.parse().ok().map(Self::Project),
        }
    }
}

const PINNED: &str = "pinned";
const ACTIVE: &str = "active";
const OTHER: &str = "other";

#[derive(Debug)]
pub struct SidebarGroup<'a> {
    pub key: GroupKey,
    pub title: String,
    pub sessions: Vec<&'a Arc<TaskSession>>,
}

pub fn is_moving(session: &TaskSession) -> bool {
    let key = HomeKey::of(session);
    let moves = matches!(key, HomeKey::Working | HomeKey::NeedsYou);
    session.is_active() && (moves || session.waits_for_time(time::now()))
}

pub fn sidebar_groups<'a>(
    state: &'a CockpitState,
    pinned: &[SessionId],
    query: &str,
) -> Vec<SidebarGroup<'a>> {
    let needle = query.trim().to_lowercase();
    let matches =
        |session: &TaskSession| needle.is_empty() || session.title.to_lowercase().contains(&needle);
    let is_pinned = |session: &TaskSession| pinned.contains(&session.id);

    let pinned_sessions: Vec<&Arc<TaskSession>> = pinned
        .iter()
        .filter_map(|id| state.session(*id))
        .filter(|session| matches(session))
        .collect();
    let free: Vec<&Arc<TaskSession>> = state
        .by_project()
        .into_iter()
        .filter(|session| !is_pinned(session) && matches(session))
        .collect();
    let (active, resting): (Vec<_>, Vec<_>) =
        free.into_iter().partition(|session| is_moving(session));

    let mut groups = Vec::new();
    if !pinned_sessions.is_empty() {
        groups.push(SidebarGroup {
            key: GroupKey::Pinned,
            title: "Pinned".to_owned(),
            sessions: pinned_sessions,
        });
    }
    if !active.is_empty() {
        groups.push(SidebarGroup {
            key: GroupKey::Active,
            title: "Active".to_owned(),
            sessions: active,
        });
    }
    for project in state.projects() {
        let sessions: Vec<&Arc<TaskSession>> = resting
            .iter()
            .copied()
            .filter(|session| session.project_id == Some(project.id))
            .collect();
        if needle.is_empty() || !sessions.is_empty() {
            groups.push(SidebarGroup {
                key: GroupKey::Project(project.id),
                title: project.name.clone(),
                sessions,
            });
        }
    }
    let other: Vec<&Arc<TaskSession>> = resting
        .iter()
        .copied()
        .filter(|session| state.project_of(session).is_none())
        .collect();
    if !other.is_empty() {
        groups.push(SidebarGroup {
            key: GroupKey::Other,
            title: "Other".to_owned(),
            sessions: other,
        });
    }
    groups
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HomeKey {
    NeedsYou,
    Working,
    Review,
    Idle,
}

impl HomeKey {
    pub const ORDER: [HomeKey; 4] = [
        HomeKey::NeedsYou,
        HomeKey::Working,
        HomeKey::Review,
        HomeKey::Idle,
    ];

    pub fn title(self) -> &'static str {
        match self {
            HomeKey::NeedsYou => "Needs you",
            HomeKey::Working => "Working",
            HomeKey::Review => "Ready for review",
            HomeKey::Idle => "Idle",
        }
    }

    pub fn of(session: &TaskSession) -> Self {
        if session.waits_for_time(time::now()) {
            return HomeKey::Idle;
        }
        let checks_failed = session.is_active() && session.gate_status == GateStatus::Failed;
        match session.agent_status {
            AgentStatus::NeedsYou | AgentStatus::GateFailed | AgentStatus::Failed => {
                HomeKey::NeedsYou
            }
            AgentStatus::Working => HomeKey::Working,
            _ if checks_failed => HomeKey::NeedsYou,
            AgentStatus::ReadyForReview => HomeKey::Review,
            AgentStatus::Idle | AgentStatus::Done => HomeKey::Idle,
        }
    }

    pub(super) fn waits_for_you(self) -> bool {
        matches!(self, HomeKey::NeedsYou | HomeKey::Review)
    }
}

#[derive(Debug)]
pub struct HomeSection<'a> {
    pub key: HomeKey,
    pub sessions: Vec<&'a Arc<TaskSession>>,
}

pub fn home_sections(state: &CockpitState, pending_only: bool) -> Vec<HomeSection<'_>> {
    let sessions = state.by_project();
    HomeKey::ORDER
        .into_iter()
        .filter(|key| !pending_only || key.waits_for_you())
        .map(|key| HomeSection {
            key,
            sessions: sessions
                .iter()
                .copied()
                .filter(|session| HomeKey::of(session) == key)
                .collect(),
        })
        .filter(|section| !section.sessions.is_empty())
        .collect()
}
