use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use ade_core::forge::{Followed, Joins, Pr, PrId, PrStage, Repo};
use ade_core::ids::SessionId;
use ade_core::lack::Lack;
use chrono::{DateTime, TimeDelta, Utc};

use super::pace::{Sight, after_a_lack};
use super::watched::{FRESH, Watched};
use crate::door::{Marks, Read};

const MOST_AT_ONCE: usize = 2;
const MOST_PRS: usize = 20;
const AFTER_A_PUSH: [i64; 2] = [5, 30];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub repo: Repo,
    pub branch: String,
    pub root: PathBuf,
    pub is_pushed: bool,
}

impl Place {
    fn is_the_same_branch_as(&self, other: &Self) -> bool {
        self.repo == other.repo && self.branch == other.branch
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Find { session: SessionId, place: Place },
    Read { pr: PrId, known: Option<Marks> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub session: SessionId,
    pub followed: Option<Followed>,
}

struct Looked {
    place: Place,
    pr: Option<PrId>,
    seeks: Vec<DateTime<Utc>>,
    was_sought: bool,
    is_asked: bool,
    lacks: usize,
}

#[derive(Default)]
pub struct Rota {
    sessions: BTreeMap<SessionId, Looked>,
    prs: HashMap<PrId, Watched>,
    on_screen: Option<SessionId>,
    is_window_open: bool,
}

fn in_seconds(now: DateTime<Utc>, all: &[i64]) -> Vec<DateTime<Utc>> {
    let after = |seconds: &i64| now.checked_add_signed(TimeDelta::try_seconds(*seconds)?);
    all.iter().filter_map(after).collect()
}

impl Rota {
    pub fn looks_at(&mut self, session: SessionId, place: Option<Place>) -> Vec<News> {
        let Some(place) = place else {
            let was = self.sessions.remove(&session);
            self.forget_the_rest();
            return Self::gone(session, was);
        };
        if let Some(looked) = self.sessions.get_mut(&session)
            && looked.place.is_the_same_branch_as(&place)
        {
            looked.place = place;
            return Vec::new();
        }
        let looked = Looked {
            place,
            pr: None,
            seeks: Vec::new(),
            was_sought: false,
            is_asked: false,
            lacks: 0,
        };
        let was = self.sessions.insert(session, looked);
        self.forget_the_rest();
        Self::gone(session, was)
    }

    fn gone(session: SessionId, was: Option<Looked>) -> Vec<News> {
        let had_a_pr = was.is_some_and(|looked| looked.pr.is_some());
        let followed = None;
        let news = had_a_pr.then_some(News { session, followed });
        news.into_iter().collect()
    }

    fn forget_the_rest(&mut self) {
        let linked = self.sessions.values().filter_map(|it| it.pr.as_ref());
        let linked: HashSet<&PrId> = linked.collect();
        self.prs.retain(|id, _| linked.contains(id));
    }

    pub fn remembers(&mut self, session: SessionId, followed: Followed) {
        let Some(id) = followed.id() else {
            return;
        };
        let Some(looked) = self.sessions.get_mut(&session) else {
            return;
        };
        let is_here = looked.place.repo == followed.repo && looked.place.branch == followed.branch;
        if !is_here || looked.pr.is_some() {
            return;
        }
        looked.pr = Some(id.clone());
        let is_over = followed.seen.as_ref().is_some_and(Pr::is_over);
        let known = Watched {
            read_at: followed.read_at,
            tried_at: followed.read_at.filter(|_| is_over),
            seen: followed.seen,
            ..Watched::default()
        };
        self.prs.entry(id).or_insert(known);
    }

    pub fn shows(&mut self, session: Option<SessionId>, now: DateTime<Utc>) {
        if self.on_screen == session {
            return;
        }
        self.on_screen = session;
        let Some(looked) = session.and_then(|id| self.sessions.get(&id)) else {
            return;
        };
        let watched = looked.pr.as_ref().and_then(|id| self.prs.get_mut(id));
        if let Some(watched) = watched {
            let is_fresh = watched.tried_at.is_some_and(|at| now - at < FRESH);
            if watched.is_over() && !is_fresh {
                watched.soon.push(now);
            }
        }
    }

    pub fn window(&mut self, is_open: bool) {
        self.is_window_open = is_open;
    }

    pub fn numbered(&mut self, session: SessionId, id: PrId) -> Vec<News> {
        let Some(looked) = self.sessions.get(&session) else {
            return Vec::new();
        };
        let is_from_here = looked.place.repo == id.repo;
        match looked.pr.as_ref() == Some(&id) || !is_from_here {
            true => Vec::new(),
            false => self.links(session, id),
        }
    }

    fn links(&mut self, session: SessionId, id: PrId) -> Vec<News> {
        if let Some(looked) = self.sessions.get_mut(&session) {
            looked.pr = Some(id.clone());
            looked.seeks.clear();
        }
        self.prs.entry(id.clone()).or_default();
        self.forget_the_rest();
        self.news_of(&id, |other| other == session)
    }

    pub fn pushed(&mut self, session: SessionId, now: DateTime<Utc>) {
        let Some(looked) = self.sessions.get_mut(&session) else {
            return;
        };
        looked.place.is_pushed = true;
        let watched = looked.pr.as_ref().and_then(|id| self.prs.get_mut(id));
        match watched.filter(|watched| !watched.is_over()) {
            Some(watched) => watched.soon = in_seconds(now, &AFTER_A_PUSH),
            None => looked.seeks = in_seconds(now, &AFTER_A_PUSH),
        }
    }

    pub fn waits_for_new_checks(
        &mut self,
        session: SessionId,
        head: &str,
        now: DateTime<Utc>,
    ) -> Vec<News> {
        let looked = self.sessions.get(&session);
        let Some(id) = looked.and_then(|looked| looked.pr.clone()) else {
            return Vec::new();
        };
        let watched = self.prs.get_mut(&id);
        match watched.is_some_and(|watched| watched.waits_for_new_checks(head, now)) {
            true => self.news_of(&id, |_| true),
            false => Vec::new(),
        }
    }

    pub fn again(&mut self, session: SessionId, now: DateTime<Utc>) {
        let Some(looked) = self.sessions.get_mut(&session) else {
            return;
        };
        match looked.pr.as_ref().and_then(|id| self.prs.get_mut(id)) {
            Some(watched) => watched.soon.push(now),
            None => looked.seeks.push(now),
        }
    }

    pub fn soon(&mut self, id: &PrId, seconds: &[i64], now: DateTime<Utc>) {
        if let Some(watched) = self.prs.get_mut(id) {
            watched.soon.extend(in_seconds(now, seconds));
        }
    }

    fn sight_of(&self, id: &PrId) -> Sight {
        let shown = self.on_screen.and_then(|id| self.sessions.get(&id));
        let is_shown = shown.is_some_and(|looked| looked.pr.as_ref() == Some(id));
        Sight {
            is_on_screen: is_shown && self.is_window_open,
            is_window_open: self.is_window_open,
        }
    }

    fn seeks_at(
        &self,
        session: SessionId,
        looked: &Looked,
        now: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        if looked.is_asked {
            return None;
        }
        let is_seen = self.is_window_open && self.on_screen == Some(session);
        let is_first = is_seen && looked.place.is_pushed && !looked.was_sought;
        let first = (is_first && looked.pr.is_none()).then_some(now);
        looked.seeks.iter().copied().chain(first).min()
    }

    fn kept_up(&self) -> Vec<&PrId> {
        let mut open: Vec<(&PrId, &Watched)> = self.prs.iter().collect();
        open.sort_by_key(|(id, watched)| {
            let changed_at = watched.seen.as_ref().map(|pr| pr.changed_at);
            let order = (self.sight_of(id).is_on_screen, changed_at);
            (std::cmp::Reverse(order), id.number)
        });
        open.into_iter().take(MOST_PRS).map(|(id, _)| id).collect()
    }

    fn plan(&self, now: DateTime<Utc>) -> Vec<(DateTime<Utc>, Ask)> {
        let finds = self.sessions.iter().filter_map(|(session, looked)| {
            let at = self.seeks_at(*session, looked, now)?;
            let (session, place) = (*session, looked.place.clone());
            Some((at, Ask::Find { session, place }))
        });
        let reads = self.kept_up().into_iter().filter_map(|id| {
            let watched = self.prs.get(id)?;
            let at = watched.next(now, self.sight_of(id))?;
            let (pr, known) = (id.clone(), watched.known(now));
            Some((at, Ask::Read { pr, known }))
        });
        let mut plan: Vec<_> = finds.chain(reads).collect();
        plan.sort_by_key(|(at, _)| *at);
        plan
    }

    pub fn next(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        match self.asked() >= MOST_AT_ONCE {
            true => None,
            false => self.plan(now).first().map(|(at, _)| *at),
        }
    }

    fn asked(&self) -> usize {
        let finds = self.sessions.values().filter(|looked| looked.is_asked);
        let reads = self.prs.values().filter(|watched| watched.is_asked);
        finds.count() + reads.count()
    }

    pub fn due(&mut self, now: DateTime<Utc>) -> Vec<Ask> {
        let free = MOST_AT_ONCE.saturating_sub(self.asked());
        let due = self.plan(now).into_iter().filter(|(at, _)| *at <= now);
        let due: Vec<Ask> = due.take(free).map(|(_, ask)| ask).collect();
        for ask in &due {
            match ask {
                Ask::Find { session, .. } => {
                    if let Some(looked) = self.sessions.get_mut(session) {
                        looked.is_asked = true;
                        looked.was_sought = true;
                        looked.seeks.retain(|at| *at > now);
                    }
                }
                Ask::Read { pr, .. } => {
                    if let Some(watched) = self.prs.get_mut(pr) {
                        watched.is_asked = true;
                        watched.soon.retain(|at| *at > now);
                    }
                }
            }
        }
        due
    }

    pub fn found(
        &mut self,
        session: SessionId,
        place: &Place,
        found: Result<Vec<PrId>, Lack>,
        now: DateTime<Utc>,
    ) -> Vec<News> {
        let sight = Sight {
            is_on_screen: self.is_window_open && self.on_screen == Some(session),
            is_window_open: self.is_window_open,
        };
        let Some(looked) = self.sessions.get_mut(&session) else {
            return Vec::new();
        };
        looked.is_asked = false;
        if !looked.place.is_the_same_branch_as(place) {
            return Vec::new();
        }
        let found = match found {
            Ok(found) => found,
            Err(lack) => {
                let again = after_a_lack(&lack, now, looked.lacks, sight);
                looked.seeks.extend(again);
                looked.lacks += 1;
                return Vec::new();
            }
        };
        looked.lacks = 0;
        let id = found.into_iter().next();
        match id.filter(|id| looked.pr.as_ref() != Some(id)) {
            Some(id) => self.links(session, id),
            None => Vec::new(),
        }
    }

    pub fn read(
        &mut self,
        id: &PrId,
        read: Result<Read<Pr>, Lack>,
        now: DateTime<Utc>,
    ) -> Vec<News> {
        let Some(watched) = self.prs.get_mut(id) else {
            return Vec::new();
        };
        watched.is_asked = false;
        watched.tried_at = Some(now);
        let lack = read.as_ref().err().cloned();
        let mut is_news = lack != watched.lack;
        watched.lacks = match lack {
            Some(_) => watched.lacks + 1,
            None => 0,
        };
        watched.lack = lack;
        if read.is_ok() {
            watched.read_at = Some(now);
        }
        if let Ok(Read::New(pr, marks)) = read
            && !watched.is_the_one_before(&pr, now)
        {
            watched.left = None;
            watched.thinks = match pr.joins {
                Joins::Unknown => watched.thinks + 1,
                _ => 0,
            };
            is_news |= watched.seen.as_ref() != Some(&pr);
            watched.seen = Some(pr);
            watched.marks = Some(marks);
            watched.whole_at = Some(now);
        }
        let mut news = self.lets_go_of_strangers(id);
        if is_news {
            news.extend(self.news_of(id, |_| true));
        }
        news
    }

    fn lets_go_of_strangers(&mut self, id: &PrId) -> Vec<News> {
        let seen = self.prs.get(id).and_then(|watched| watched.seen.as_ref());
        let Some(branch) = seen.map(|pr| pr.branch.clone()) else {
            return Vec::new();
        };
        let mut news = Vec::new();
        for (session, looked) in &mut self.sessions {
            if looked.pr.as_ref() == Some(id) && looked.place.branch != branch {
                looked.pr = None;
                news.push(News {
                    session: *session,
                    followed: None,
                });
            }
        }
        self.forget_the_rest();
        news
    }

    fn news_of(&self, id: &PrId, is_for: impl Fn(SessionId) -> bool) -> Vec<News> {
        let Some(watched) = self.prs.get(id) else {
            return Vec::new();
        };
        let linked = self
            .sessions
            .iter()
            .filter(|(session, looked)| looked.pr.as_ref() == Some(id) && is_for(**session));
        let news = linked.map(|(session, looked)| News {
            session: *session,
            followed: Some(Followed {
                stage: watched
                    .seen
                    .as_ref()
                    .map_or(PrStage::Open, |pr| pr.state.into()),
                seen: watched.seen.clone(),
                read_at: watched.read_at,
                lack: watched.lack.clone(),
                ..Followed::found(id, looked.place.branch.clone())
            }),
        });
        news.collect()
    }
}
