use std::sync::Arc;

use ade_core::{AgentStatus, GateStatus, ProjectId, SessionId, TaskSession, time};
use ade_words as say;

use super::state::CockpitState;
use crate::signal::Sign;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKey {
    Pinned,
    NeedsYou,
    Working,
    Project(ProjectId),
    Other,
}

const PINNED: &str = "pinned";
const NEEDS_YOU: &str = "needs-you";
const WORKING: &str = "working";
const WORKING_BEFORE: &str = "active";
const OTHER: &str = "other";

impl GroupKey {
    pub fn name(self) -> String {
        match self {
            Self::Pinned => PINNED.to_owned(),
            Self::NeedsYou => NEEDS_YOU.to_owned(),
            Self::Working => WORKING.to_owned(),
            Self::Other => OTHER.to_owned(),
            Self::Project(id) => id.to_string(),
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        match name {
            PINNED => Some(Self::Pinned),
            NEEDS_YOU => Some(Self::NeedsYou),
            WORKING | WORKING_BEFORE => Some(Self::Working),
            OTHER => Some(Self::Other),
            id => id.parse().ok().map(Self::Project),
        }
    }

    pub(super) fn in_order(state: &CockpitState) -> impl Iterator<Item = Self> {
        let above = [Self::Pinned, Self::NeedsYou, Self::Working];
        let projects = state.projects().iter();
        let projects = projects.map(|project| Self::Project(project.id));
        above.into_iter().chain(projects).chain([Self::Other])
    }

    fn of(section: HomeKey) -> Option<Self> {
        match section {
            HomeKey::NeedsYou => Some(Self::NeedsYou),
            HomeKey::Working => Some(Self::Working),
            HomeKey::Away | HomeKey::Review | HomeKey::Idle => None,
        }
    }
}

#[derive(Debug)]
pub struct SidebarGroup<'a> {
    pub key: GroupKey,
    pub title: String,
    pub sessions: Vec<&'a Arc<TaskSession>>,
}

impl<'a> SidebarGroup<'a> {
    pub(super) fn of(
        state: &CockpitState,
        key: GroupKey,
        sessions: Vec<&'a Arc<TaskSession>>,
    ) -> Option<Self> {
        let title = match key {
            GroupKey::Pinned => say::signal::pinned().to_owned(),
            GroupKey::NeedsYou => say::signal::needs_you().to_owned(),
            GroupKey::Working => say::signal::working().to_owned(),
            GroupKey::Other => say::signal::other().to_owned(),
            GroupKey::Project(id) => state.project(id)?.name.clone(),
        };
        let stands = matches!(key, GroupKey::Project(_)) || !sessions.is_empty();
        stands.then_some(Self {
            key,
            title,
            sessions,
        })
    }
}

pub fn is_moving(session: &TaskSession) -> bool {
    session.is_active() && GroupKey::of(HomeKey::of(session)).is_some()
}

pub fn sidebar_groups<'a>(state: &'a CockpitState, pinned: &[SessionId]) -> Vec<SidebarGroup<'a>> {
    type Sessions<'a> = Vec<&'a Arc<TaskSession>>;
    let is_free = |session: &&Arc<TaskSession>| !pinned.contains(&session.id);
    let pinned: Sessions<'a> = pinned.iter().filter_map(|id| state.session(*id)).collect();
    let shown = state.on_home().into_iter().filter(is_free);
    let (needy, others): (Sessions<'a>, Sessions<'a>) = shown
        .partition(|session| GroupKey::of(state.section_of(session)) == Some(GroupKey::NeedsYou));
    let (working, resting): (Sessions<'a>, Sessions<'a>) = others
        .into_iter()
        .partition(|session| GroupKey::of(state.section_of(session)) == Some(GroupKey::Working));

    let within = |key: GroupKey| -> Sessions<'a> {
        let resting = resting.iter().copied();
        match key {
            GroupKey::Pinned => pinned.clone(),
            GroupKey::NeedsYou => needy.clone(),
            GroupKey::Working => working.clone(),
            GroupKey::Project(id) => resting
                .filter(|session| session.project_id == Some(id))
                .collect(),
            GroupKey::Other => resting
                .filter(|session| state.project_of(session).is_none())
                .collect(),
        }
    };
    let groups = GroupKey::in_order(state);
    groups
        .filter_map(|key| SidebarGroup::of(state, key, within(key)))
        .collect()
}

pub fn by_project(state: &CockpitState) -> Vec<SidebarGroup<'_>> {
    let shown = state.on_home();
    let within = |key: GroupKey| -> Vec<&Arc<TaskSession>> {
        let shown = shown.iter().copied();
        match key {
            GroupKey::Project(id) => shown
                .filter(|session| session.project_id == Some(id))
                .collect(),
            _ => shown
                .filter(|session| state.project_of(session).is_none())
                .collect(),
        }
    };
    let projects = state.projects().iter();
    let keys = projects.map(|project| GroupKey::Project(project.id));
    keys.chain([GroupKey::Other])
        .filter_map(|key| SidebarGroup::of(state, key, within(key)))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HomeKey {
    NeedsYou,
    Away,
    Working,
    Review,
    Idle,
}

impl HomeKey {
    pub const ORDER: [HomeKey; 5] = [
        HomeKey::NeedsYou,
        HomeKey::Away,
        HomeKey::Working,
        HomeKey::Review,
        HomeKey::Idle,
    ];

    pub fn title(self) -> &'static str {
        match self {
            HomeKey::NeedsYou => say::signal::needs_you(),
            HomeKey::Away => say::home::while_away(),
            HomeKey::Working => say::home::working(),
            HomeKey::Review => say::home::ready(),
            HomeKey::Idle => say::home::at_rest(),
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            HomeKey::NeedsYou => "needs-you",
            HomeKey::Away => "away",
            HomeKey::Working => "working",
            HomeKey::Review => "review",
            HomeKey::Idle => "at-rest",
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

    pub(crate) fn told_by(sign: Sign, session: &TaskSession) -> Self {
        match (sign, Self::of(session)) {
            (_, HomeKey::NeedsYou) => HomeKey::NeedsYou,
            (sign, _) if sign.needs_me() => HomeKey::NeedsYou,
            (sign, _) if sign.works() => HomeKey::Working,
            (Sign::Ready, _) => HomeKey::Review,
            _ => HomeKey::Idle,
        }
    }

    pub(super) fn waits_for_you(self) -> bool {
        matches!(self, HomeKey::NeedsYou | HomeKey::Review)
    }
}
