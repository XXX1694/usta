use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventId, PlanUsage, Project, ProjectId, SessionId, TaskSession, Team,
    Timeline, TimelineChange, TraceEvent, time,
};
use chrono::{DateTime, TimeDelta, Utc};

use super::aside::{Aside, Extent};
use super::first_tasks::FirstTasks;
use super::groups::HomeKey;
use super::left_open::LeftOpen;
use super::queued::Queued;
use super::teams::TeamsOf;
use super::ways::Ways;
use crate::forge::PrMood;

const ENDED_LIMIT: usize = 8;
const CUT_NEEDS_YOU_FOR: TimeDelta = TimeDelta::days(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Projects,
    Session(SessionId),
    SessionRemoved(SessionId),
    Timeline {
        session: SessionId,
        change: TimelineChange,
        trimmed_before: u64,
    },
    TimelineTrimmed(SessionId),
    EarlierRead(SessionId),
    SubagentsLeft(SessionId),
    Draft(SessionId),
    Committed(SessionId),
    HistoryRenewed,
    AnswerLost(EventId),
    PrNeedsYou(SessionId),
    PrMade(SessionId),
    Queue,
    Ways,
}

#[derive(Debug, Default)]
pub struct CockpitState {
    projects: Vec<Arc<Project>>,
    sessions: Vec<Arc<TaskSession>>,
    pub(super) timelines: HashMap<SessionId, Timeline>,
    pub(super) read_back: HashMap<SessionId, Extent>,
    pub(super) aside: Aside,
    pub(super) teams: TeamsOf,
    protected: HashSet<SessionId>,
    deleted: HashSet<SessionId>,
    first_tasks: FirstTasks,
    pub(super) left_open: LeftOpen,
    pub(super) moods: HashMap<SessionId, PrMood>,
    runs_since: DateTime<Utc>,
    queue: Queued,
    ways: Ways,
}

fn was_cut_off(session: &TaskSession) -> bool {
    session.agent_status == AgentStatus::Failed
        && !session.archived
        && session.trouble.as_ref().is_some_and(|trouble| {
            trouble.cut_short && time::now() - trouble.since < CUT_NEEDS_YOU_FOR
        })
}

impl CockpitState {
    pub fn since(runs_since: DateTime<Utc>) -> Self {
        Self {
            runs_since,
            ..Self::default()
        }
    }

    pub(super) fn goes_on_since_the_host_began(&mut self) {
        self.runs_since = DateTime::<Utc>::MIN_UTC;
    }

    pub(super) fn as_it_stands(&self, id: SessionId) -> impl Fn(TraceEvent) -> TraceEvent + use<> {
        let is_active = self.session(id).is_some_and(|it| it.is_active());
        let runs_since = self.runs_since;
        move |event| match is_active && event.started_at >= runs_since {
            true => event,
            false => event.settled(),
        }
    }

    pub fn queue(&self) -> &Queued {
        &self.queue
    }

    pub fn ways(&self) -> &Ways {
        &self.ways
    }

    pub fn projects(&self) -> &[Arc<Project>] {
        &self.projects
    }

    pub fn project(&self, id: ProjectId) -> Option<&Arc<Project>> {
        self.projects.iter().find(|project| project.id == id)
    }

    pub fn project_at(&self, root: &Path) -> Option<&Arc<Project>> {
        self.projects.iter().find(|project| project.root == root)
    }

    pub fn project_of(&self, session: &TaskSession) -> Option<&Arc<Project>> {
        session.project_id.and_then(|id| self.project(id))
    }

    pub fn sessions(&self) -> &[Arc<TaskSession>] {
        &self.sessions
    }

    pub fn session(&self, id: SessionId) -> Option<&Arc<TaskSession>> {
        self.sessions.iter().find(|session| session.id == id)
    }

    pub fn active_sessions(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.sessions.iter().filter(|session| session.is_active())
    }

    pub fn is_open(&self, session: &TaskSession) -> bool {
        session.is_active() || self.left_open.has(session)
    }

    fn open_sessions(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        let alone = self.sessions.iter().filter(|session| self.is_open(session));
        let alone = alone.filter(|session| !self.ways.stands_behind(session.id));
        alone.chain(self.ways.faces())
    }

    pub fn sessions_in(&self, project: ProjectId) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.open_sessions()
            .filter(move |session| session.project_id == Some(project))
    }

    pub fn unassigned_sessions(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        self.open_sessions()
            .filter(|session| self.project_of(session).is_none())
    }

    pub fn by_project(&self) -> Vec<&Arc<TaskSession>> {
        let mut ordered: Vec<&Arc<TaskSession>> = self
            .projects
            .iter()
            .flat_map(|project| self.sessions_in(project.id))
            .collect();
        ordered.extend(self.unassigned_sessions());
        ordered
    }

    pub fn cut_off(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        let cut = self.sessions.iter().filter(|session| was_cut_off(session));
        cut.filter(|session| !self.ways.stands_behind(session.id))
    }

    pub fn is_listed(&self, session: &TaskSession) -> bool {
        self.is_open(session) || was_cut_off(session)
    }

    pub fn on_home(&self) -> Vec<&Arc<TaskSession>> {
        let mut shown = self.by_project();
        shown.extend(self.cut_off().filter(|session| !self.is_open(session)));
        shown
    }

    pub fn section_of(&self, session: &TaskSession) -> HomeKey {
        let own = HomeKey::of(session);
        let is_at_rest = matches!(own, HomeKey::Review | HomeKey::Idle);
        let may_tell = is_at_rest && self.is_open(session) && !session.waits_for_time(time::now());
        let mood = self.moods.get(&session.id).filter(|_| may_tell);
        mood.map_or(own, |mood| mood.section())
    }

    pub fn pending(&self) -> Vec<&Arc<TaskSession>> {
        self.on_home()
            .into_iter()
            .filter(|session| self.section_of(session).waits_for_you())
            .collect()
    }

    pub fn in_progress(&self) -> Vec<&Arc<TaskSession>> {
        self.by_project()
            .into_iter()
            .filter(|session| !self.section_of(session).waits_for_you())
            .collect()
    }

    pub fn quiet_projects(&self) -> Vec<(&Arc<Project>, Option<&Arc<TaskSession>>)> {
        self.projects
            .iter()
            .filter(|project| self.sessions_in(project.id).next().is_none())
            .filter(|project| {
                let mut cut = self.cut_off();
                !cut.any(|session| session.project_id == Some(project.id))
            })
            .map(|project| (project, self.last_ended(project.id)))
            .collect()
    }

    pub fn last_ended(&self, project: ProjectId) -> Option<&Arc<TaskSession>> {
        self.sessions
            .iter()
            .filter(|session| !session.is_active() && !session.archived)
            .filter(|session| session.project_id == Some(project))
            .max_by_key(|session| session.updated_at)
    }

    pub fn protect(&mut self, sessions: impl IntoIterator<Item = SessionId>) {
        self.protected.clear();
        self.protected.extend(sessions);
    }

    pub fn anyone_working(&self) -> bool {
        self.active_sessions()
            .any(|session| session.agent_status == AgentStatus::Working)
    }

    pub fn needs_you_count(&self) -> usize {
        let shown = self.on_home().into_iter();
        shown
            .filter(|session| self.section_of(session) == HomeKey::NeedsYou)
            .count()
    }

    pub fn plan(&self) -> Option<PlanUsage> {
        self.sessions
            .iter()
            .filter(|session| session.plan.is_some())
            .max_by_key(|session| session.updated_at)
            .and_then(|session| session.plan)
    }

    pub fn timeline(&self, session: SessionId) -> Option<&Timeline> {
        self.timelines.get(&session)
    }

    pub fn team(&self, session: SessionId) -> Option<&Team> {
        self.teams.of(session)
    }

    pub fn apply(&mut self, event: &BusEvent, changes: &mut Vec<Change>) {
        let is_of_a_group = self.ways.hears(event);
        if let BusEvent::Variants(group) = event {
            let tasks = group.variants.iter().map(|variant| variant.task);
            let known = self.queue.gives_away(tasks);
            known.into_iter().for_each(|task| self.ways.takes(task));
        }
        if !is_of_a_group {
            self.takes(event, changes);
        }
        let is_of_a_session = matches!(event, BusEvent::Session(_) | BusEvent::ProjectRemoved(_));
        if is_of_a_group || is_of_a_session {
            self.ways.looks_again(&self.sessions);
        }
        if is_of_a_group {
            changes.push(Change::Ways);
        }
    }

    fn takes(&mut self, event: &BusEvent, changes: &mut Vec<Change>) {
        match event {
            BusEvent::Project(project) => {
                match self
                    .projects
                    .iter_mut()
                    .find(|known| known.id == project.id)
                {
                    Some(known) => *known = Arc::clone(project),
                    None => self.projects.push(Arc::clone(project)),
                }
                self.projects
                    .sort_by_key(|project| (project.position, project.created_at, project.id));
                changes.push(Change::Projects);
            }
            BusEvent::ProjectRemoved(id) => self.remove_project(*id, changes),
            BusEvent::Session(session) => self.upsert_session(session, changes),
            BusEvent::SessionDeleted(id) => self.delete_session(*id, changes),
            BusEvent::Trace(trace) => {
                let session = trace.session_id;
                if self.session(session).is_none() {
                    return;
                }
                self.teams.hear(trace);
                let timeline = self.timelines.entry(session).or_default();
                let Some(change) = timeline.apply(Arc::clone(trace)) else {
                    return;
                };
                changes.push(Change::Timeline {
                    session,
                    change,
                    trimmed_before: timeline.trimmed(),
                });
                if self.cut_the_beginning(session) {
                    changes.push(Change::TimelineTrimmed(session));
                }
            }
            other => {
                if self.queue.hears(other) {
                    changes.push(Change::Queue);
                }
            }
        }
    }

    fn remove_project(&mut self, id: ProjectId, changes: &mut Vec<Change>) {
        let before = self.projects.len();
        self.projects.retain(|project| project.id != id);
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.sessions)
            .into_iter()
            .partition(|session| session.project_id == Some(id));
        self.sessions = kept;
        for session in gone {
            self.forget_the_chat(session.id);
            changes.push(Change::SessionRemoved(session.id));
        }
        if self.projects.len() != before {
            changes.push(Change::Projects);
        }
    }

    pub(super) fn know_the_first_task(&mut self, id: SessionId, title: String) {
        self.first_tasks.learn(id, title);
        if let Some(known) = self.sessions.iter_mut().find(|known| known.id == id) {
            self.first_tasks.stamp(known);
        }
    }

    pub(super) fn mark(&mut self, id: SessionId, edit: impl FnOnce(&mut TaskSession)) -> bool {
        let known = self.sessions.iter_mut().find(|known| known.id == id);
        let marked = known.map(|known| edit(Arc::make_mut(known)));
        marked.is_some()
    }

    fn delete_session(&mut self, id: SessionId, changes: &mut Vec<Change>) {
        self.deleted.insert(id);
        self.forget_the_chat(id);
        self.first_tasks.forget(id);
        let before = self.sessions.len();
        self.sessions.retain(|session| session.id != id);
        if self.sessions.len() != before {
            changes.push(Change::SessionRemoved(id));
        }
    }

    fn upsert_session(&mut self, session: &Arc<TaskSession>, changes: &mut Vec<Change>) {
        if self.deleted.contains(&session.id) {
            return;
        }
        self.left_open.hear(session);
        let mut rested = rests(session.agent_status);
        let mut heard = Arc::clone(session);
        self.first_tasks.stamp(&mut heard);
        match self
            .sessions
            .iter_mut()
            .find(|known| known.id == session.id)
        {
            Some(known) => {
                rested |= rests(known.agent_status);
                if known.has_marks() || heard.has_marks() {
                    Arc::make_mut(&mut heard).keep_marks(known);
                }
                *known = heard;
            }
            None => self.sessions.push(heard),
        }
        changes.push(Change::Session(session.id));
        if rested {
            self.teams.rests(session.id);
        }
        if rested
            && self
                .timelines
                .get_mut(&session.id)
                .is_some_and(Timeline::subagents_left)
        {
            changes.push(Change::SubagentsLeft(session.id));
        }
        while self.ended_count() > ENDED_LIMIT {
            let Some(oldest) = self.oldest_replaceable() else {
                break;
            };
            let removed = self.sessions.remove(oldest);
            self.forget_the_chat(removed.id);
            changes.push(Change::SessionRemoved(removed.id));
        }
    }

    fn ended_count(&self) -> usize {
        self.sessions
            .iter()
            .filter(|session| !session.is_active())
            .count()
    }

    fn oldest_replaceable(&self) -> Option<usize> {
        self.sessions.iter().position(|session| {
            !self.is_open(session)
                && !self.protected.contains(&session.id)
                && self.ways.of_session(session.id).is_none()
                && session
                    .project_id
                    .and_then(|project| self.last_ended(project))
                    .is_none_or(|latest| latest.id != session.id)
        })
    }
}

pub fn rests(status: AgentStatus) -> bool {
    !matches!(
        status,
        AgentStatus::Working | AgentStatus::NeedsYou | AgentStatus::GateFailed
    )
}
