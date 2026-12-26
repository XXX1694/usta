use std::collections::HashMap;
use std::sync::Arc;

use ade_core::forge::{AgentIs, Here, MendAsk, MendStand, Pr, Repair, Step, Try, WhyOff};
use ade_core::{BusEvent, Lack, SessionId, Store, TaskSession, TraceEvent, TracePayload, time};
use ade_forge::{Fall, Keeper, News, Place, falls_of};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::task::spawn_blocking;

use super::Word;
use super::deliver::Delivered;
use super::drive::{Drive, said};
use super::said::takes_messages;
use crate::awake::Need;

mod agent;
mod one;
mod sends;

use one::Mend;

const WHOLE: u8 = 100;
const PLAN_IS_ASKED_AGAIN: TimeDelta = TimeDelta::hours(1);
const A_LOG_IS_ASKED_AGAIN: TimeDelta = TimeDelta::minutes(2);

pub(crate) enum MendWord {
    Seen(Box<News>),
    Read(SessionId, String, Result<Vec<Fall>, Lack>),
    Sent(SessionId, Try, Delivered),
}

#[derive(Default)]
pub(super) struct Mends {
    keeper: Option<Keeper>,
    known: HashMap<SessionId, Mend>,
}

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Mends {
    pub(super) fn told(&self) -> Vec<BusEvent> {
        let has_news = |mend: &Mend| mend.repair.why_off.is_none() || mend.pr.is_some();
        let all = self.known.iter().filter(|(_, mend)| has_news(mend));
        all.map(|(session, mend)| mend.told(*session)).collect()
    }

    pub(super) fn need(&mut self, now: DateTime<Utc>) -> Need {
        let needs = self.known.values_mut().map(|mend| mend.need(now));
        needs.max().unwrap_or_default()
    }

    fn looks_away(&self, session: SessionId) {
        if let Some(keeper) = &self.keeper {
            keeper.looks_at(session, None);
        }
    }

    pub(super) fn forgets(&mut self, session: SessionId) {
        if self.known.remove(&session).is_some() {
            self.looks_away(session);
        }
    }

    pub(super) fn hear_a_prompt(&mut self, row: &TraceEvent) {
        let Some(mend) = self.known.get_mut(&row.session_id) else {
            return;
        };
        let TracePayload::Text { text } = &row.payload else {
            return;
        };
        let is_ours = mend.typed.as_deref().map(squeezed) == Some(squeezed(text));
        if !is_ours && row.agent_id.is_none() {
            let seen = mend.pr.as_ref().map(|pr| pr.head.clone());
            let head = seen.or_else(|| mend.tip.as_ref().map(|tip| tip.head.clone()));
            mend.begun_by_the_person_at = head;
        }
    }
}

impl Drive {
    fn keeps_an_eye(&mut self) -> Option<&Keeper> {
        if self.mends.keeper.is_none() {
            let own = self.own.clone();
            let hears = move |news| drop(own.send(Word::Mend(MendWord::Seen(Box::new(news)))));
            match Keeper::start(Arc::clone(&self.grounds.doors), hears) {
                Ok(keeper) => {
                    keeper.window(true);
                    self.mends.keeper = Some(keeper);
                }
                Err(error) => tracing::error!(%error, "nobody can follow the pull requests"),
            }
        }
        self.mends.keeper.as_ref()
    }

    async fn follows_the_pr(&mut self, id: SessionId) {
        let Some(session) = self.sessions.get(&id).cloned() else {
            return;
        };
        self.learns_the_tip(&session).await;
        let Some(mend) = self.mends.known.get(&id) else {
            return;
        };
        let pr = mend.repair.pr.clone();
        let branch = mend.tip.as_ref().and_then(|tip| tip.branch.clone());
        let Some(branch) = branch else {
            return tracing::warn!("a session without a branch has no PR to follow");
        };
        let place = Place {
            repo: pr.repo.clone(),
            branch,
            root: session.project_root.clone(),
            is_pushed: true,
        };
        if let Some(keeper) = self.keeps_an_eye() {
            keeper.looks_at(id, Some(place));
            keeper.numbered(id, pr);
        }
    }

    pub(super) async fn mends_rise(&mut self) {
        let repairs = match self.desk.asks(Store::repairs).await {
            Ok(repairs) => repairs,
            Err(error) => return said(Err(error)),
        };
        for (id, repair) in repairs {
            let known = self.desk.asks(move |store| store.session(id)).await;
            let Ok(Some(session)) = known else {
                continue;
            };
            self.sessions.insert(id, Arc::new(session));
            let is_on = repair.why_off.is_none();
            self.mends.known.insert(id, Mend::of(repair));
            self.recalls_the_last(id).await;
            if is_on {
                self.follows_the_pr(id).await;
            }
        }
    }

    pub(super) async fn mends_are_asked(&mut self, id: SessionId, ask: &MendAsk) {
        match ask {
            MendAsk::On(pr) => {
                let known = self.mends.known.remove(&id);
                let known = known.map(|mend| mend.repair);
                let mut repair = known
                    .filter(|repair| repair.pr == *pr)
                    .unwrap_or_else(|| Repair::of(pr.clone()));
                repair.is_asked_for_again();
                self.mends.known.insert(id, Mend::of(repair));
                self.recalls_the_last(id).await;
                self.mends.looks_away(id);
                self.follows_the_pr(id).await;
            }
            MendAsk::Off => {
                let Some(mend) = self.mends.known.get_mut(&id) else {
                    return;
                };
                mend.repair.why_off = Some(WhyOff::Person);
                mend.stand = MendStand::Stopped(WhyOff::Person);
                self.mends.looks_away(id);
            }
        }
        self.keeps_the_repair(id).await;
        self.tells_of_the_mend(id);
    }

    async fn keeps_the_repair(&self, id: SessionId) {
        let Some(mend) = self.mends.known.get(&id) else {
            return;
        };
        let repair = mend.repair.clone();
        let kept = move |store: &Store| store.keep_repair(id, &repair, time::now());
        said(self.desk.asks(kept).await);
    }

    fn tells_of_the_mend(&self, id: SessionId) {
        if let Some(mend) = self.mends.known.get(&id) {
            self.desk.bus.publish(mend.told(id));
        }
    }

    pub(super) async fn mend_hears(&mut self, word: MendWord) {
        match word {
            MendWord::Seen(news) => {
                let News { session, followed } = *news;
                let seen = followed.and_then(|followed| followed.seen);
                let is_over = seen.as_ref().is_some_and(Pr::is_over);
                let Some(mend) = self.mends.known.get_mut(&session) else {
                    return;
                };
                if is_over {
                    self.mends.forgets(session);
                    let gone = self.desk.asks(move |store| store.forget_repair(session));
                    said(gone.await);
                    self.desk.bus.publish(BusEvent::Mending(session, None));
                } else if let Some(seen) = seen.filter(|seen| seen.id == mend.repair.pr) {
                    mend.pr = Some(seen);
                }
            }
            MendWord::Read(id, head, read) => {
                let Some(mend) = self.mends.known.get_mut(&id) else {
                    return;
                };
                mend.is_reading = false;
                match read {
                    Ok(falls) => {
                        mend.logs_rest = None;
                        mend.falls = Some((head, falls));
                    }
                    Err(lack) => {
                        tracing::debug!(?lack, "a log waits to be read again");
                        let soon = time::now() + A_LOG_IS_ASKED_AGAIN;
                        let until = match lack {
                            Lack::Limited { until } => until.unwrap_or(soon).max(soon),
                            _ => soon,
                        };
                        mend.logs_rest = Some((head, until));
                    }
                }
            }
            MendWord::Sent(id, made, how) => self.was_sent(id, made, how).await,
        }
    }

    async fn was_sent(&mut self, id: SessionId, made: Try, how: Delivered) {
        let Some(mend) = self.mends.known.get_mut(&id) else {
            return;
        };
        mend.is_sending = false;
        match how {
            Delivered::Heard(at) | Delivered::Before(at) => {
                mend.heard_at = Some(at);
                mend.repair.takes(made);
            }
            Delivered::NotHeard => mend.repair.why_off = Some(WhyOff::NotHeard),
            Delivered::NotFree => return,
            Delivered::NotKept(error) => return said(Err(error)),
        }
        self.keeps_the_repair(id).await;
        self.looks_at_the_mend(id, time::now()).await;
    }

    pub(super) async fn mends_go_round(&mut self) {
        let now = time::now();
        let on = self.mends.known.iter();
        let on = on.filter(|(_, mend)| mend.repair.why_off.is_none());
        for id in on.map(|(id, _)| *id).collect::<Vec<_>>() {
            self.looks_at_the_mend(id, now).await;
        }
    }

    async fn learns_the_tip(&mut self, session: &TaskSession) -> bool {
        let root = session.project_root.clone();
        let tip = spawn_blocking(move || ade_git::tip(&root)).await;
        let Ok(Ok(Some(tip))) = tip else {
            return false;
        };
        let Some(mend) = self.mends.known.get_mut(&session.id) else {
            return false;
        };
        let before = mend.tip.replace(tip.clone());
        let was_sent = tip.is_sent && before.is_some_and(|before| before != tip);
        if was_sent && let Some(keeper) = &self.mends.keeper {
            keeper.pushed(session.id);
        }
        true
    }

    fn plan_rests_until(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        if !self.rules.keeps_the_reserve(now) {
            return None;
        }
        let line = WHOLE.saturating_sub(self.rules.reserve);
        let reached = self.plan.iter().filter(|seen| seen.used_at(now) >= line);
        let resets = reached.map(|seen| seen.resets_at.unwrap_or(now + PLAN_IS_ASKED_AGAIN));
        resets.max()
    }

    async fn looks_at_the_mend(&mut self, id: SessionId, now: DateTime<Utc>) {
        let Some(session) = self.sessions.get(&id).cloned() else {
            return;
        };
        if !self.learns_the_tip(&session).await {
            return;
        }
        let terminal = self.agent_of(id);
        let seat = terminal.and_then(|terminal| self.desk.seat_of(&session, terminal));
        let may_hear = seat.is_some() && takes_messages(&session) && !self.is_at_a_task(id);
        let is_at_work = terminal.is_some() && self.is_at_a_task(id);
        let plan_rests_until = self.plan_rests_until(now);
        self.reads_the_logs(&session, now);
        let Some(mend) = self.mends.known.get_mut(&id) else {
            return;
        };
        let (Some(pr), Some(tip)) = (&mend.pr, &mend.tip) else {
            return;
        };
        let here = Here {
            head: &tip.head,
            is_sent: tip.is_sent,
            agent: match is_at_work || mend.is_sending {
                true => AgentIs::AtWork,
                false => mend.agent_in(&session, terminal, now),
            },
            may_it_hear: may_hear && !mend.is_sending,
            lacks_a_log: mend.lacks_a_log(),
            does_a_person_work: mend.begun_by_the_person_at.as_deref() == Some(&*pr.head),
            plan_rests_until,
        };
        let fell: Vec<_> = mend.falls_here().iter().map(|it| it.fell.clone()).collect();
        let step = mend.repair.next(pr, &fell, &here);
        let mut is_changed = true;
        match &step {
            Step::Stops(why) => mend.repair.why_off = Some(*why),
            Step::Mended(tries) => {
                mend.mended = Some((pr.head.clone(), *tries));
                mend.repair.begins_anew();
            }
            _ => is_changed = false,
        }
        let stand = mend.stands_after(&step);
        let is_news = std::mem::replace(&mut mend.stand, stand.clone()) != stand;
        let is_off = mend.repair.why_off.is_some();
        if is_off {
            self.mends.looks_away(id);
        }
        if is_changed {
            self.keeps_the_repair(id).await;
        }
        if is_news {
            self.tells_of_the_mend(id);
        }
        if let (Step::Sends(made), Some(terminal)) = (step, terminal) {
            self.sends_the_logs(&session, terminal, made).await;
        }
    }

    fn reads_the_logs(&mut self, session: &TaskSession, now: DateTime<Utc>) {
        let Some(mend) = self.mends.known.get_mut(&session.id) else {
            return;
        };
        let Some(pr) = mend.wants_the_logs(now).cloned() else {
            return;
        };
        mend.is_reading = true;
        let (doors, own) = (Arc::clone(&self.grounds.doors), self.own.clone());
        let (id, root) = (session.id, session.project_root.clone());
        spawn_blocking(move || {
            let door = doors.door(pr.id.repo.kind);
            let read = door.and_then(|door| falls_of(&*door, &pr, &ade_git::secrets_of(&root)));
            let _ = own.send(Word::Mend(MendWord::Read(id, pr.head, read)));
        });
    }

    pub(super) fn mends_hear_a_prompt(&mut self, row: &TraceEvent) {
        self.mends.hear_a_prompt(row);
    }
}
