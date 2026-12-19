use std::sync::Arc;

use ade_core::{AgentStatus, ProjectId, SessionId, TaskSession};

use super::state::CockpitState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKey {
    Pinned,
    Working,
    Project(ProjectId),
    Other,
}

#[derive(Debug)]
pub struct SidebarGroup<'a> {
    pub key: GroupKey,
    pub title: String,
    pub sessions: Vec<&'a Arc<TaskSession>>,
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
    let (working, waiting): (Vec<_>, Vec<_>) = free
        .into_iter()
        .partition(|session| session.agent_status == AgentStatus::Working);

    let mut groups = Vec::new();
    if !pinned_sessions.is_empty() {
        groups.push(SidebarGroup {
            key: GroupKey::Pinned,
            title: "Pinned".to_owned(),
            sessions: pinned_sessions,
        });
    }
    if !working.is_empty() {
        groups.push(SidebarGroup {
            key: GroupKey::Working,
            title: "Working".to_owned(),
            sessions: working,
        });
    }
    for project in state.projects() {
        let sessions: Vec<&Arc<TaskSession>> = waiting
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
    let other: Vec<&Arc<TaskSession>> = waiting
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
