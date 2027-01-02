use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use ade_core::forge::{Commit, Followed, JobId, Merging, Outcome, Pr, PrId, PrStage, Repo, Rules};
use ade_core::{Lack, SessionId, StoreAsk};
use ade_forge::Door;
use gpui_kit::{AppContext as _, Context};

use super::Heard;
use crate::cockpit::{Change, Cockpit};
use crate::forge::WayIn;
use crate::motion::now;
use crate::tokens::waits;

const AFTER_A_MERGE: [i64; 4] = [0, 2, 10, 60];
const AFTER_A_START: [i64; 3] = [3, 10, 30];
const MOST_NEWER: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrDeed {
    Merging,
    RunningAgain,
    Creating,
}

#[derive(Clone, Debug)]
pub struct Refusal {
    pub why: Lack,
    pub head: String,
    pub at: Instant,
}

#[derive(Default)]
pub(super) struct Deeds {
    going: HashMap<SessionId, (PrDeed, u64)>,
    pub(super) since: HashMap<SessionId, Instant>,
    begun: u64,
    kept: HashMap<PrId, Lack>,
    refused: HashMap<SessionId, Refusal>,
    newer: HashMap<SessionId, Vec<Commit>>,
    rules: HashMap<Repo, Heard<Rules>>,
    ways: HashMap<Repo, Merging>,
    dropped: Vec<PrId>,
}

impl Deeds {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.going.remove(&session);
        self.since.remove(&session);
        self.refused.remove(&session);
        self.newer.remove(&session);
    }

    pub(super) fn repos_without_rules(&self) -> Vec<Repo> {
        let missing = self.rules.iter();
        let missing = missing.filter(|(_, heard)| matches!(heard, Heard::Missing(_)));
        missing.map(|(repo, _)| repo.clone()).collect()
    }

    pub(super) fn forgets_the_rules_of(&mut self, repo: &Repo) {
        self.rules.remove(repo);
    }

    pub(super) fn hears(&mut self, session: SessionId, followed: Option<&Followed>) {
        let Some(seen) = followed.and_then(|followed| followed.seen.as_ref()) else {
            return;
        };
        let going = self.going.get(&session).map(|(deed, _)| deed);
        let is_done = match going {
            Some(PrDeed::Merging) => PrStage::from(seen.state) != PrStage::Open,
            Some(PrDeed::RunningAgain) => seen.is_going(),
            Some(PrDeed::Creating) => true,
            None => false,
        };
        if is_done {
            self.going.remove(&session);
        }
    }
}

impl Cockpit {
    pub fn pr_deed(&self, session: SessionId) -> Option<PrDeed> {
        let going = self.forge.deeds.going.get(&session);
        going.map(|(deed, _)| *deed)
    }

    pub fn refusal_of(&self, session: SessionId) -> Option<&Refusal> {
        let refusal = self.forge.deeds.refused.get(&session)?;
        let seen = self.pr_of(session)?.seen.as_ref()?;
        let is_so = refusal.why == Lack::Moved || seen.head == refusal.head;
        (is_so && !seen.is_over()).then_some(refusal)
    }

    pub fn newer_there(&self, session: SessionId) -> &[Commit] {
        let newer = self.forge.deeds.newer.get(&session);
        newer.map_or(&[], Vec::as_slice)
    }

    pub fn rules_of(&self, repo: &Repo) -> Option<&Rules> {
        match self.forge.deeds.rules.get(repo)? {
            Heard::Here(rules) => Some(rules),
            _ => None,
        }
    }

    pub fn way_of_merging(&self, repo: &Repo) -> Option<Merging> {
        let last = self.forge.deeds.ways.get(repo).copied();
        self.rules_of(repo)?.way(last)
    }

    pub fn choose_the_way(&mut self, repo: &Repo, way: Merging, cx: &mut Context<Self>) {
        self.forge.deeds.ways.insert(repo.clone(), way);
        cx.notify();
    }

    pub fn has_dropped_the_branch_of(&self, pr: &PrId) -> bool {
        self.forge.deeds.dropped.contains(pr)
    }

    pub fn read_the_rules(&mut self, repo: &Repo, once_more: bool, cx: &mut Context<Self>) {
        let known = self.forge.deeds.rules.get(repo);
        let is_missing = matches!(known, Some(Heard::Missing(_)));
        if known.is_some() && !(once_more && is_missing) {
            return;
        }
        let Some(doors) = self.doors() else {
            return;
        };
        self.forge.deeds.rules.insert(repo.clone(), Heard::Reading);
        let asked = repo.clone();
        let read = cx.background_spawn(async move {
            let read = doors.door(asked.kind).and_then(|door| door.rules(&asked));
            let lack = read.as_ref().err();
            let way = lack.and_then(|lack| WayIn::out_of(lack, &*doors));
            (read, way)
        });
        let repo = repo.clone();
        cx.spawn(async move |this, cx| {
            let (read, way) = read.await;
            let heard = match read {
                Ok(rules) => Heard::Here(Arc::new(rules)),
                Err(lack) => Heard::Missing(lack),
            };
            this.update(cx, |this, cx| {
                this.forge.ways_in.learns(&repo, way);
                this.forge.deeds.rules.insert(repo, heard);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn begins_a_deed(
        &mut self,
        session: SessionId,
        deed: PrDeed,
        cx: &Context<Self>,
    ) -> bool {
        if self.forge.deeds.going.contains_key(&session) {
            return false;
        }
        self.forge.deeds.refused.remove(&session);
        self.forge.deeds.newer.remove(&session);
        self.forge.deeds.begun += 1;
        let number = self.forge.deeds.begun;
        self.forge.deeds.going.insert(session, (deed, number));
        self.minds_how_long_it_takes(session, cx);
        true
    }

    pub(super) fn pr_was_made(
        &mut self,
        session: SessionId,
        made: Result<PrId, Lack>,
        cx: &mut Context<Self>,
    ) {
        match made {
            Ok(id) => {
                self.name_the_pr(session, id);
                self.lets_go_in_a_while(session, cx);
                cx.emit(Change::PrMade(session));
            }
            Err(why) => {
                self.forge.deeds.going.remove(&session);
                self.write_the_prs(
                    vec![StoreAsk::Pr {
                        session,
                        followed: None,
                    }],
                    cx,
                );
                let (head, at) = (String::new(), now(cx));
                self.forge
                    .deeds
                    .refused
                    .insert(session, Refusal { why, head, at });
            }
        }
        cx.notify();
    }

    pub fn why_no_pr_was_made(&self, session: SessionId) -> Option<&Lack> {
        let refusal = self.forge.deeds.refused.get(&session)?;
        refusal.head.is_empty().then_some(&refusal.why)
    }

    fn does_there(
        &mut self,
        session: SessionId,
        deed: PrDeed,
        does: impl FnOnce(&dyn Door, &Pr) -> Result<(), Lack> + Send + 'static,
        cx: &mut Context<Self>,
    ) -> bool {
        let seen = self.pr_of(session).and_then(|known| known.seen.clone());
        let (Some(doors), Some(pr)) = (self.doors(), seen) else {
            return false;
        };
        if !self.begins_a_deed(session, deed, cx) {
            return false;
        }
        let (id, head) = (pr.id.clone(), pr.head.clone());
        let done = cx.background_spawn(async move {
            let door = doors.door(pr.id.repo.kind)?;
            does(&*door, &pr)
        });
        cx.spawn(async move |this, cx| {
            let done = done.await;
            this.update(cx, |this, cx| this.was_done(session, &id, head, done, cx))
                .ok();
        })
        .detach();
        cx.notify();
        true
    }

    fn was_done(
        &mut self,
        session: SessionId,
        id: &PrId,
        head: String,
        done: Result<(), Lack>,
        cx: &mut Context<Self>,
    ) {
        let deed = self.pr_deed(session);
        match done {
            Ok(()) => {
                let soon: &[i64] = match deed {
                    Some(PrDeed::Merging) => &AFTER_A_MERGE,
                    _ => &AFTER_A_START,
                };
                self.look_soon(id, soon);
                self.lets_go_in_a_while(session, cx);
            }
            Err(why) => {
                self.forge.deeds.going.remove(&session);
                if why == Lack::Moved {
                    self.fetch_what_is_newer(session, cx);
                }
                self.look_at_the_pr_again(session);
                let at = now(cx);
                let refusal = Refusal { why, head, at };
                self.forge.deeds.refused.insert(session, refusal);
                cx.notify();
            }
        }
        cx.notify();
    }

    fn lets_go_in_a_while(&self, session: SessionId, cx: &Context<Self>) {
        let going = self.forge.deeds.going.get(&session);
        let Some(number) = going.map(|(_, number)| *number) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(waits::A_SERVER_ANSWERS)
                .await;
            this.update(cx, |this, cx| {
                let going = &mut this.forge.deeds.going;
                if going.get(&session).is_some_and(|(_, now)| *now == number) {
                    going.remove(&session);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn fetch_what_is_newer(&self, session: SessionId, cx: &Context<Self>) {
        let known = self.state().session(session);
        let Some(root) = known.map(|session| session.project_root.clone()) else {
            return;
        };
        let folder = root.clone();
        let fetched = cx.background_spawn(async move {
            ade_git::fetch_own_branch(&folder)?;
            ade_git::newer_there(&folder, MOST_NEWER)
        });
        cx.spawn(async move |this, cx| {
            let newer = fetched.await.unwrap_or_else(|error| {
                tracing::warn!(kind = %error.in_short(), "newer commits were not fetched");
                Vec::new()
            });
            this.update(cx, |this, cx| {
                this.forge.deeds.newer.insert(session, newer);
                this.refresh_git(&root, cx);
            })
            .ok();
        })
        .detach();
    }

    pub fn merge_the_pr(
        &mut self,
        session: SessionId,
        head: String,
        way: Merging,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(followed) = self.pr_of(session).cloned() else {
            return false;
        };
        let begun = StoreAsk::Pr {
            session,
            followed: Some(Box::new(Followed {
                stage: PrStage::Merging,
                ..Followed::clone(&followed)
            })),
        };
        self.write_the_prs(vec![begun], cx);
        let does = move |door: &dyn Door, pr: &Pr| door.merge(&pr.id, way, &head);
        self.does_there(session, PrDeed::Merging, does, cx)
    }

    pub fn run_the_checks_again(&mut self, session: SessionId, cx: &mut Context<Self>) -> bool {
        let does = |door: &dyn Door, pr: &Pr| {
            let has = |wanted: &Outcome| pr.checks.iter().any(|it| it.outcome == *wanted);
            let kinds = [Outcome::NotRun, Outcome::Failed, Outcome::Cancelled];
            let wanted = kinds.into_iter().find(has).unwrap_or(Outcome::Failed);
            let these = pr.checks.iter().filter(|check| check.outcome == wanted);
            let mut jobs: Vec<JobId> = these.filter_map(|check| check.job).collect();
            jobs.dedup();
            door.run_again(&pr.id, &jobs)
        };
        self.does_there(session, PrDeed::RunningAgain, does, cx)
    }

    pub fn why_the_branch_stays(&self, pr: &PrId) -> Option<&Lack> {
        self.forge.deeds.kept.get(pr)
    }

    pub fn delete_the_branch(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let seen = self.pr_of(session).and_then(|known| known.seen.clone());
        let (Some(doors), Some(pr)) = (self.doors(), seen) else {
            return;
        };
        let id = pr.id.clone();
        self.forge.deeds.kept.remove(&id);
        let done = cx.background_spawn(async move {
            let door = doors.door(pr.id.repo.kind)?;
            door.delete_branch(&pr.id.repo, &pr.branch, &pr.head)
        });
        cx.spawn(async move |this, cx| {
            let done = done.await;
            this.update(cx, |this, cx| {
                match done {
                    Ok(()) => this.forge.deeds.dropped.push(id),
                    Err(why) => {
                        this.forge.deeds.kept.insert(id, why);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
