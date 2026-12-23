use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ade_core::team::Member;
use ade_core::{
    AgentStatus, EventId, Picture, STOPPED_BY_THE_PERSON, SessionId, Standing, TaskSession, Team,
    Teams, Timeline, TraceEvent, time,
};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::Context;

use super::{Cockpit, PanelTab, rests};
use crate::format::counted;

const ONE_WORKS: &str = "subagent working";
const MANY_WORK: &str = "subagents working";

#[derive(Clone, Debug, PartialEq, Eq)]
enum Repose {
    AtWork,
    LeadStopped(String),
    Stuck(String),
    Stopped,
    AtRest,
}

impl Repose {
    fn of(session: &TaskSession) -> Self {
        let status = session.agent_status;
        let trouble = session.trouble.as_ref();
        let why = match (status, trouble) {
            (AgentStatus::GateFailed, _) => session.attention.clone().unwrap_or_default(),
            (AgentStatus::NeedsYou, Some(trouble)) => trouble.cause.brief().to_owned(),
            (AgentStatus::Idle | AgentStatus::ReadyForReview, _)
                if session.activity.as_deref() == Some(STOPPED_BY_THE_PERSON) =>
            {
                return Repose::Stopped;
            }
            _ if rests(status) => return Repose::AtRest,
            _ => return Repose::AtWork,
        };
        match session.waits_for_subagents {
            true => Repose::LeadStopped(why),
            false => Repose::Stuck(why),
        }
    }
}

#[derive(Debug)]
struct Known {
    revision: u64,
    second: i64,
    repose: Repose,
    pictures: Vec<Rc<Picture>>,
    marked: HashSet<EventId>,
}

impl Known {
    fn of(teams: &Teams, repose: Repose, at: DateTime<Utc>) -> Self {
        let pictures = teams.all().iter().map(|team| {
            let picture = team.picture(at);
            Rc::new(match &repose {
                Repose::AtWork => picture,
                Repose::LeadStopped(why) => picture.lead_stops(why),
                Repose::Stuck(why) => picture.lead_stops(why).at_rest(),
                Repose::Stopped => picture.lead_was_stopped().at_rest(),
                Repose::AtRest => picture.at_rest(),
            })
        });
        let pictures: Vec<Rc<Picture>> = pictures.collect();
        Self {
            revision: teams.revision(),
            second: at.timestamp(),
            repose,
            marked: pictures.iter().flat_map(|it| it.marked()).collect(),
            pictures,
        }
    }

    fn is_fresh(&self, teams: &Teams, repose: &Repose, at: DateTime<Utc>) -> bool {
        let is_the_same = self.revision == teams.revision() && self.repose == *repose;
        let stands = matches!(repose, Repose::AtRest | Repose::Stopped | Repose::Stuck(_));
        is_the_same && (stands || self.second == at.timestamp())
    }

    fn member(&self, key: EventId) -> Option<&Member> {
        let mut pictures = self.pictures.iter().rev();
        pictures.find_map(|picture| picture.member(key))
    }
}

#[derive(Debug, Default)]
pub(super) struct TeamsOf {
    teams: HashMap<SessionId, Teams>,
    known: RefCell<HashMap<SessionId, Rc<Known>>>,
    replays: bool,
}

impl TeamsOf {
    pub(super) fn of(&self, session: SessionId) -> Option<&Team> {
        self.teams
            .get(&session)?
            .latest()
            .filter(|team| !team.is_empty())
    }

    pub(super) fn hear(&mut self, event: &TraceEvent) {
        self.teams.entry(event.session_id).or_default().hear(event);
    }

    pub(super) fn retell(&mut self, id: SessionId, stored: &[TraceEvent], known: &Timeline) {
        let known = known.told_events().map(|event| &**event);
        let mut events: Vec<&TraceEvent> = stored.iter().chain(known).collect();
        events.sort_by_key(|event| (event.started_at, event.id));
        let teams = self.teams.entry(id).or_default();
        *teams = teams.retold(events);
    }

    pub(super) fn rests(&mut self, session: SessionId) {
        if let Some(teams) = self.teams.get_mut(&session) {
            teams.let_go(time::now());
        }
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.teams.remove(&session);
        self.known.get_mut().remove(&session);
    }

    fn known(&self, session: SessionId, repose: Repose) -> Option<Rc<Known>> {
        let teams = self.teams.get(&session)?;
        let at = time::now();
        let mut all = self.known.borrow_mut();
        let known = all.get(&session);
        if let Some(known) = known.filter(|known| known.is_fresh(teams, &repose, at)) {
            return Some(Rc::clone(known));
        }
        let fresh = Rc::new(Known::of(teams, repose, at));
        all.insert(session, Rc::clone(&fresh));
        Some(fresh)
    }
}

impl Cockpit {
    pub fn team(&self) -> Option<&Team> {
        self.state().team(self.selected()?)
    }

    fn known_team(&self) -> Option<Rc<Known>> {
        let session = self.selected_session()?;
        let repose = Repose::of(session);
        self.state().teams.known(session.id, repose)
    }

    pub(crate) fn picture_of_the_team(&self) -> Option<Rc<Picture>> {
        self.team()?;
        self.known_team()?.pictures.last().cloned()
    }

    pub(crate) fn worked(&self, member: EventId, at: DateTime<Utc>) -> Option<TimeDelta> {
        let known = self.known_team()?;
        Some(known.member(member)?.worked(at))
    }

    pub(crate) fn name_of(&self, member: EventId) -> Option<String> {
        let known = self.known_team()?;
        let task = known.member(member)?.task();
        (!task.is_empty()).then(|| task.to_owned())
    }

    pub(crate) fn counted_crew(&self, told: &str) -> Option<String> {
        if !told.ends_with(ONE_WORKS) && !told.ends_with(MANY_WORK) {
            return None;
        }
        let picture = self.picture_of_the_team()?;
        let count = |wanted: fn(Standing) -> bool| {
            let all = picture.members.iter().map(Member::standing);
            all.filter(|standing| wanted(*standing)).count()
        };
        let at_work = picture.at_work();
        let waiting = count(|it| matches!(it, Standing::Waits | Standing::AsksYou));
        Some(match (at_work, waiting) {
            (0, 0) => return None,
            (1, 0) => format!("1 {ONE_WORKS}"),
            (_, 0) => format!("{at_work} {MANY_WORK}"),
            (0, _) => format!("{} waiting", counted(waiting, "subagent")),
            (1, _) => format!("1 {ONE_WORKS}, {waiting} waiting"),
            _ => format!("{at_work} {MANY_WORK}, {waiting} waiting"),
        })
    }

    pub(crate) fn needs_a_sign(&self, member: EventId) -> bool {
        self.known_team()
            .is_some_and(|known| known.marked.contains(&member))
    }

    pub(crate) fn steps_back(&mut self, replays: bool, cx: &mut Context<Self>) {
        if self.state.teams.replays != replays {
            self.state.teams.replays = replays;
            cx.notify();
        }
    }

    pub fn has_stepped_back(&self) -> bool {
        let is_seen = self.panel_shown() && self.panel_tab() == PanelTab::Team;
        self.state.teams.replays && is_seen && !self.asks_something()
    }

    fn asks_something(&self) -> bool {
        let session = self.selected_session();
        session.is_some_and(|session| {
            let told = self.state().timeline(session.id);
            let is_open = told.is_some_and(|told| told.awaiting_user().is_some());
            is_open || session.agent_status == AgentStatus::NeedsYou
        })
    }
}
