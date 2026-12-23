use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ade_core::team::Member;
use ade_core::{EventId, Picture, SessionId, Standing, Team, Teams, TraceEvent, time};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::Context;

use super::{Cockpit, PanelTab, rests};
use crate::format::counted;

const ONE_WORKS: &str = "subagent working";
const MANY_WORK: &str = "subagents working";

#[derive(Debug)]
struct Known {
    revision: u64,
    second: i64,
    at_rest: bool,
    pictures: Vec<Rc<Picture>>,
    marked: HashSet<EventId>,
}

impl Known {
    fn of(teams: &Teams, at_rest: bool, at: DateTime<Utc>) -> Self {
        let pictures = teams.all().iter().map(|team| {
            let picture = team.picture(at);
            Rc::new(match at_rest {
                true => picture.at_rest(),
                false => picture,
            })
        });
        let pictures: Vec<Rc<Picture>> = pictures.collect();
        Self {
            revision: teams.revision(),
            second: at.timestamp(),
            at_rest,
            marked: pictures.iter().flat_map(|it| it.marked()).collect(),
            pictures,
        }
    }

    fn is_fresh(&self, teams: &Teams, at_rest: bool, at: DateTime<Utc>) -> bool {
        let is_the_same = self.revision == teams.revision() && self.at_rest == at_rest;
        is_the_same && (at_rest || self.second == at.timestamp())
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

    pub(super) fn hear_again(&mut self, stored: &[TraceEvent]) {
        stored.iter().for_each(|event| self.hear(event));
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

    fn known(&self, session: SessionId, at_rest: bool) -> Option<Rc<Known>> {
        let teams = self.teams.get(&session)?;
        let at = time::now();
        let mut all = self.known.borrow_mut();
        let known = all.get(&session);
        if let Some(known) = known.filter(|known| known.is_fresh(teams, at_rest, at)) {
            return Some(Rc::clone(known));
        }
        let fresh = Rc::new(Known::of(teams, at_rest, at));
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
        let at_rest = rests(session.agent_status);
        self.state().teams.known(session.id, at_rest)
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
        let at_work = count(|it| matches!(it, Standing::Starts | Standing::Works));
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

    pub(crate) fn has_stepped_back(&self) -> bool {
        let is_seen = self.panel_shown() && self.panel_tab() == PanelTab::Team;
        self.state.teams.replays && is_seen
    }
}
