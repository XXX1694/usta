use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::team::Member;
use ade_core::{
    AgentStatus, EventId, Picture, SessionId, Standing, Surface, TaskSession, Team, Teams,
    Timeline, Toil, TraceEvent, time,
};
use ade_words::{self as say, Told, Tongue, tongue};
use chrono::{DateTime, TimeDelta, Utc};

use super::{Cockpit, CockpitState, rests};
use crate::crew::{Names, role_of, together};
use crate::glass::Helper;

const MOST_AWAITED: usize = 2;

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
            (AgentStatus::GateFailed, _) => session.attention_said().unwrap_or_default(),
            (AgentStatus::NeedsYou, Some(trouble)) => trouble.cause.said(),
            (AgentStatus::Idle | AgentStatus::ReadyForReview, _)
                if session
                    .doing()
                    .is_some_and(|doing| doing.act.is(&Told::Interrupted)) =>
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
    tongue: Tongue,
    pictures: Vec<Rc<Picture>>,
    names: Vec<Names>,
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
            tongue: tongue(),
            names: pictures.iter().map(|picture| Names::of(picture)).collect(),
            pictures,
        }
    }

    fn is_fresh(&self, teams: &Teams, repose: &Repose, at: DateTime<Utc>) -> bool {
        let is_the_same =
            self.revision == teams.revision() && self.repose == *repose && self.tongue == tongue();
        let stands = matches!(repose, Repose::AtRest | Repose::Stopped | Repose::Stuck(_));
        is_the_same && (stands || self.second == at.timestamp())
    }

    fn picture_with(&self, key: EventId) -> Option<&Picture> {
        let mut pictures = self.pictures.iter().rev();
        let found = pictures.find(|picture| picture.member(key).is_some());
        found.map(Rc::as_ref)
    }

    fn member(&self, key: EventId) -> Option<&Member> {
        self.picture_with(key)?.member(key)
    }
}

#[derive(Debug, Default)]
pub(super) struct TeamsOf {
    teams: HashMap<SessionId, Teams>,
    known: RefCell<HashMap<SessionId, Rc<Known>>>,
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

    pub(super) fn says_it_anew(&mut self, timelines: &HashMap<SessionId, Timeline>) {
        for (session, teams) in &mut self.teams {
            let Some(timeline) = timelines.get(session) else {
                continue;
            };
            let told = timeline.told_events().map(|event| (event.id, &**event));
            teams.says_it_anew(&told.collect());
        }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Awaited {
    Named { names: String, at_work: usize },
    Many { at_work: usize },
}

impl Awaited {
    pub(crate) fn in_a_list(&self) -> String {
        match self {
            Self::Named { names, .. } => say::crew::waiting_for(names),
            Self::Many { .. } => self.in_a_number(),
        }
    }

    pub(crate) fn in_a_number(&self) -> String {
        let (Self::Named { at_work, .. } | Self::Many { at_work }) = self;
        match at_work {
            0 => say::crew::waiting_for_agents().to_owned(),
            at_work => say::crew::so_many_at_work(*at_work),
        }
    }

    pub(crate) fn of_claude(&self) -> String {
        match self {
            Self::Named { names, .. } => say::crew::claude_waits_for(names),
            Self::Many { .. } => say::crew::claude_waits().to_owned(),
        }
    }
}

impl CockpitState {
    pub(crate) fn awaited(&self, session: &TaskSession) -> Option<Awaited> {
        self.team(session.id)?;
        session
            .doing()
            .filter(|doing| doing.toil() == Toil::Waits)?;
        let known = self.teams.known(session.id, Repose::of(session))?;
        let picture = known.pictures.last()?;
        let open = picture.each_agent_once().filter(|member| member.is_open());
        let open: Vec<EventId> = open.filter_map(Member::key).collect();
        let own = picture.main.waits_for();
        let awaited = if own.is_empty() { &open } else { own };
        if open.is_empty() {
            return None;
        }
        let names = known.names.last()?;
        let named = awaited.iter().filter_map(|key| names.short(*key));
        let named: Vec<String> = named.map(str::to_owned).collect();
        let at_work = picture.at_work();
        Some(match awaited.len() {
            1..=MOST_AWAITED if named.len() == awaited.len() => Awaited::Named {
                names: together(&named, MOST_AWAITED),
                at_work,
            },
            _ => Awaited::Many { at_work },
        })
    }
}

impl Cockpit {
    pub fn team(&self) -> Option<&Team> {
        self.state().team(self.selected()?)
    }

    fn known_team(&self) -> Option<Rc<Known>> {
        self.known_team_of(self.selected()?)
    }

    fn known_team_of(&self, id: SessionId) -> Option<Rc<Known>> {
        let session = self.state().session(id)?;
        self.state().teams.known(id, Repose::of(session))
    }

    fn is_told_beside(&self, member: EventId) -> Option<SessionId> {
        let beside = self.beside()?;
        let timeline = self.state().timeline(beside)?;
        timeline.event(member).map(|_| beside)
    }

    fn team_with(&self, member: EventId) -> Option<Rc<Known>> {
        match self.is_told_beside(member) {
            Some(beside) => self.known_team_of(beside),
            None => self.known_team(),
        }
    }

    pub(crate) fn is_of_the_latest_team(&self, member: EventId) -> bool {
        let session = self.is_told_beside(member).or(self.selected());
        let session = session.filter(|id| self.state().team(*id).is_some());
        let known = session.and_then(|id| self.known_team_of(id));
        let latest = known.as_ref().and_then(|known| known.pictures.last());
        latest.is_some_and(|picture| picture.member(member).is_some())
    }

    pub(crate) fn picture_of_the_team(&self) -> Option<Rc<Picture>> {
        self.team_of_the_panel()?;
        let known = self.known_team_of(self.panel_session()?)?;
        known.pictures.last().cloned()
    }

    pub(crate) fn worked(&self, member: EventId, at: DateTime<Utc>) -> Option<TimeDelta> {
        let known = self.team_with(member)?;
        Some(known.member(member)?.worked(at))
    }

    pub(crate) fn short_name_of(&self, member: EventId) -> Option<String> {
        let known = self.team_with(member)?;
        let mut names = known.names.iter().rev();
        let short = names.find_map(|names| names.short(member));
        short.map(str::to_owned)
    }

    pub(crate) fn helper_named(&self, agent_id: &str) -> Option<String> {
        let known = self.known_team()?;
        let mut members = known.pictures.iter().flat_map(|picture| &picture.members);
        let member = members.find(|member| member.agent_id() == Some(agent_id))?;
        self.short_name_of(member.key()?)
    }

    pub(crate) fn helpers_on(&self, session: &TaskSession, surface: Surface) -> Vec<Helper> {
        let Some(known) = self.known_team_of(session.id) else {
            return Vec::new();
        };
        let Some((picture, names)) = known.pictures.last().zip(known.names.last()) else {
            return Vec::new();
        };
        let acted = self.agents_on(session, surface);
        let is_the_only_device = self.device_surfaces(session.id) == [surface];
        let is_here = |member: &&Member| {
            let has_acted = acted.iter().flatten();
            let has_acted = has_acted
                .map(String::as_str)
                .any(|it| member.agent_id() == Some(it));
            has_acted || (is_the_only_device && member.drives_a_device())
        };
        let open = picture.each_agent_once().filter(|member| member.is_open());
        let here = open.filter(is_here).filter_map(|member| {
            let key = member.key()?;
            let known_as = member.agent_id().map(str::to_owned);
            Some(Helper {
                agent: known_as.unwrap_or_else(|| key.to_string()),
                role: role_of(member),
                name: names.short(key)?.to_owned(),
            })
        });
        here.collect()
    }

    pub(crate) fn standing_of(&self, member: EventId) -> Option<Standing> {
        Some(self.team_with(member)?.member(member)?.standing())
    }

    pub(crate) fn is_unplaced(&self, member: EventId) -> bool {
        let known = self.team_with(member);
        known.is_some_and(|known| known.pictures.iter().any(|it| it.is_unplaced(member)))
    }

    pub(crate) fn also_heard_as(&self, launch: EventId) -> Vec<EventId> {
        let known = self.team_with(launch);
        let pictures = known.iter().flat_map(|known| &known.pictures);
        pictures
            .flat_map(|picture| picture.also_heard_as(launch))
            .collect()
    }

    pub(crate) fn counts(&self, member: EventId) -> bool {
        let known = self.team_with(member);
        let picture = known.as_ref().and_then(|known| known.picture_with(member));
        picture.is_none_or(|picture| picture.counts(member))
    }

    pub(crate) fn launched_by(&self, member: EventId) -> Option<EventId> {
        let known = self.team_with(member);
        let pictures = known.iter().flat_map(|known| &known.pictures);
        let mut found = pictures.filter_map(|picture| picture.member(member));
        found.next_back()?.launched_by()
    }

    pub(crate) fn depth_of(&self, member: EventId) -> usize {
        let known = self.team_with(member);
        let pictures = known.iter().flat_map(|known| &known.pictures);
        let mut depths = pictures
            .filter(|picture| picture.member(member).is_some())
            .map(|picture| picture.depth(member));
        depths.next_back().unwrap_or_default()
    }

    pub(crate) fn awaited(&self) -> Option<Awaited> {
        self.state().awaited(self.selected_session()?)
    }
}
