use chrono::{DateTime, TimeDelta, Utc};

use super::beat::{Role, project_id, session_id};
use super::cast;
use super::tongue::in_the_tongue;
use crate::demo::script::CONTEXT_WINDOW;
use crate::fact::Line;
use crate::session::TaskSession;
use crate::telemetry::{ContextUsage, PlanUsage, SessionTask};

pub(super) fn opened(role: &Role, now: DateTime<Utc>) -> TaskSession {
    let project = cast::PROJECTS[role.project].0;
    let folder = match role.slot {
        Some(slot) => format!("~/demo/.worktrees/{}/{slot}-{}", project.name, role.key),
        None => format!("~/demo/{}", project.name),
    };
    let index = u32::try_from(role.project).unwrap_or(0);
    let began = now - TimeDelta::seconds(i64::from(role.began));
    let tasks = role.tasks.iter().map(|task| in_the_tongue(task));
    let mut session = TaskSession::new(
        in_the_tongue(role.title),
        in_the_tongue(role.prompt),
        folder,
    )
    .with_id(session_id(role.key))
    .with_project(project_id(index))
    .with_agent(role.agent)
    .with_model(role.model)
    .with_branch(role.branch)
    .with_agent_status(role.status)
    .with_permission_mode(role.mode)
    .with_diff(role.diff)
    .orchestrating(role.orchestrates)
    .with_tasks(tasks.map(SessionTask::new).collect())
    .with_timestamps(began, now);
    session.slot = role.slot;
    session.effort = role.effort;
    session.strangers = role.strangers();
    if let Some(visitor) = role.visitor {
        visitor.joins(&mut session, now);
    }
    if let Some(activity) = role.activity {
        let turned = now - TimeDelta::seconds(i64::from(role.turn));
        session.goes_back_to(Line::recalled(activity), turned);
        session.turn_started_at = Some(turned);
    }
    if let Some(attention) = role.attention {
        session.asks_for(Line::recalled(attention));
    }
    session.agent_mode = Some(role.mode);
    session.heard_at = Some(now - TimeDelta::seconds(i64::from(role.heard)));
    session.context = (role.context > 0).then_some(ContextUsage {
        used_tokens: role.context,
        window_tokens: CONTEXT_WINDOW,
    });
    session.plan = role.plan.map(|(five_hour, weekly)| PlanUsage {
        five_hour_percent: Some(five_hour),
        weekly_percent: Some(weekly),
        ..PlanUsage::default()
    });
    session
}
