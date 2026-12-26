use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{
    Begins, BusEvent, GroupState, ProjectId, QueueReason, QueuedTask, SessionId, Size, TaskSession,
    Touched, Variant, VariantGroup, VariantGroupId, time,
};
use chrono::{DateTime, Utc};
use tokio::task::spawn_blocking;

use super::{News, Weight};
use crate::queue::Word;
use crate::queue::drive::{Drive, said};
use crate::queue::places::{Ground, Look, Plan};
use crate::queue::round::goes_on_for_the_person;

const WORDS_COME_WITHIN: chrono::TimeDelta = chrono::TimeDelta::seconds(15);

fn weighed(folder: &std::path::Path, base: &str) -> Option<(Size, Touched)> {
    let weighed = ade_git::weighed_since(folder, base);
    let weighed = weighed
        .inspect_err(|error| tracing::warn!(kind = %error.in_short(), "a variant is not weighed"));
    let weighed = weighed.ok()?;
    let size = Size {
        files: u32::try_from(weighed.len()).unwrap_or(u32::MAX),
        added: weighed.iter().map(|it| it.added).sum(),
        removed: weighed.iter().map(|it| it.removed).sum(),
    };
    let known = weighed.iter().filter(|it| it.was_there);
    Some((size, Touched::by(known.map(|it| it.path.as_str()))))
}

impl Drive {
    pub(in crate::queue) fn is_held_back(
        &self,
        task: &QueuedTask,
        ground: &Ground<'_>,
    ) -> Option<Look> {
        let group = self.variants.of_task(task.id)?;
        if group.begins == Begins::InLine {
            let nobody: HashMap<ProjectId, usize> = HashMap::new();
            let ground = Ground {
                copies: &nobody,
                free_space: None,
                ..*ground
            };
            return Some(ground.looks_at(task));
        }
        if let Plan::IsKept(_) = ground.plan_for(task) {
            return Some(Look::Waits(QueueReason::Reserve));
        }
        let was_here = self.variants.was_here.contains(&group.id);
        Some(match self.rules.paused && was_here {
            true => Look::Waits(QueueReason::Paused),
            false => Look::Goes,
        })
    }

    pub(in crate::queue) fn needs_copies(&self, task: &QueuedTask) -> Option<VariantGroupId> {
        let group = self.variants.of_task(task.id)?;
        (!group.has_copies).then_some(group.id)
    }

    pub(super) fn folder_of(&self, variant: &Variant) -> Option<std::path::PathBuf> {
        let session = self.sessions.get(&variant.session)?;
        session.slot.map(|_| session.project_root.clone())
    }

    fn turn_of(&self, variant: &Variant) -> Option<DateTime<Utc>> {
        self.sessions.get(&variant.session)?.turn_started_at
    }

    fn works_again(&self, variant: &Variant) -> bool {
        let task = self.task(variant.task);
        let session = self.sessions.get(&variant.session);
        let both = task.zip(session);
        both.is_some_and(|(task, session)| goes_on_for_the_person(task, session))
    }

    pub(super) fn somebody_works_again(&self, group: &VariantGroup) -> bool {
        group
            .variants
            .iter()
            .any(|variant| self.works_again(variant))
    }

    fn lets_old_proofs_go(&mut self, id: VariantGroupId) {
        let Some(group) = self.variants.group(id).filter(|it| !it.is_decided()) else {
            return;
        };
        let is_old = |it: &&Variant| it.proof.is_of_an_earlier_turn(self.turn_of(it));
        let old: Vec<u8> = group
            .variants
            .iter()
            .filter(is_old)
            .map(|it| it.no)
            .collect();
        if old.is_empty() {
            return;
        }
        self.stops_judging(id);
        for no in &old {
            self.variants.weighing.remove(&(id, *no));
        }
        self.variants.changes(id, |group| {
            group.is_judged = false;
            for variant in group.variants.iter_mut().filter(|it| old.contains(&it.no)) {
                variant.proof.begins_anew();
            }
        });
    }

    fn weighs(&mut self, id: VariantGroupId) {
        let Some(group) = self.variants.group(id) else {
            return;
        };
        let is_due = |variant: &&Variant| {
            let is_over = variant.course.step.is_over();
            let is_asked = self.variants.weighing.contains(&(id, variant.no));
            let is_new = variant.proof.looked_at.is_none();
            is_over && is_new && !is_asked && !self.works_again(variant)
        };
        let due: Vec<_> = group
            .variants
            .iter()
            .filter(is_due)
            .map(|variant| (variant.no, variant.task, self.folder_of(variant)))
            .collect();
        let base = group.base.clone();
        for (no, task, folder) in due {
            self.variants.weighing.insert((id, no));
            let (own, desk, base) = (self.own.clone(), self.desk.clone(), base.clone());
            let looked_at = time::now();
            tokio::spawn(async move {
                let runs = desk.asks(move |store| store.runs_of(task)).await;
                let runs = runs.unwrap_or_default();
                let dollars: Vec<f64> = runs.iter().filter_map(|run| run.dollars).collect();
                let found = spawn_blocking(move || weighed(&folder?, &base)).await;
                let (size, touched) = found.ok().flatten().unzip();
                let weight = Weight {
                    size,
                    touched: touched.unwrap_or_default(),
                    dollars: (!dollars.is_empty()).then(|| dollars.iter().sum()),
                    looked_at,
                };
                let _ = own.send(Word::Variants(News::Weighed(id, no, weight)));
            });
        }
    }

    fn said_by(&self, session: SessionId) -> Option<String> {
        let proofs = self.proofs.get(&session)?;
        let said = proofs.iter().max_by_key(|proof| proof.began_at)?;
        let turn = self.sessions.get(&session)?.turn_started_at;
        if turn.is_some_and(|began| said.ended_at < began) {
            return None;
        }
        ade_core::variants::first_words(said.said.as_deref()?)
    }

    fn learns_what_was_said(&mut self, id: VariantGroupId) {
        let Some(group) = self.variants.group(id) else {
            return;
        };
        let over = group.variants.iter();
        let over = over.filter(|variant| variant.course.step.is_over());
        let told: Vec<_> = over
            .map(|variant| {
                (
                    variant.no,
                    variant.course.step,
                    self.said_by(variant.session),
                )
            })
            .collect();
        self.variants.changes(id, |group| {
            for (no, step, said) in told {
                if let Some(variant) = group.variant_mut(no) {
                    variant.proof.ended = Some(step);
                    variant.proof.said = said.or(variant.proof.said.take());
                }
            }
        });
    }

    fn waits_for_words(&self, id: VariantGroupId, now: DateTime<Utc>) -> bool {
        let waits = |variant: &Variant| {
            let session = self.sessions.get(&variant.session);
            let turn = session.and_then(|session| session.turn_started_at);
            let rested = session.and_then(|session| session.rested_at);
            let since = rested.map_or(variant.course.since, |at| at.max(variant.course.since));
            let mut proofs = self.proofs.get(&variant.session).into_iter().flatten();
            let is_told = proofs.any(|proof| turn.is_none_or(|began| proof.ended_at >= began));
            let is_done = variant.course.step == ade_core::QueueStep::Done;
            is_done && !is_told && now - since < WORDS_COME_WITHIN
        };
        let group = self.variants.group(id);
        group.is_some_and(|group| group.variants.iter().any(waits))
    }

    async fn came_to(&self, group: &VariantGroup) -> Option<u8> {
        let of_the_group = |id: SessionId| group.of_session(id).is_some();
        let since = group.made_at;
        let mut others = self.sessions.values().filter(|it| !of_the_group(it.id));
        if others.any(|other| other.heard_at.is_some_and(|heard| heard >= since)) {
            return None;
        }
        let (mut from, mut to) = (None::<u8>, None::<u8>);
        for task in group.variants.iter().map(|variant| variant.task) {
            let runs = self.desk.asks(move |store| store.runs_of(task)).await;
            for run in runs.unwrap_or_default() {
                let lowest = [from, run.five_hour.from].into_iter().flatten().min();
                (from, to) = (lowest, to.max(run.five_hour.to));
            }
        }
        to?.checked_sub(from?)
    }

    pub(in crate::queue) async fn goes_round_the_variants(&mut self, now: DateTime<Utc>) {
        let all: Vec<VariantGroupId> = self.variants.groups.iter().map(|it| it.id).collect();
        for id in all {
            self.lets_old_proofs_go(id);
            self.weighs(id);
            let ended = self.variants.group(id);
            let ended = ended.filter(|it| it.state == GroupState::Running && it.is_over());
            if let Some(group) = ended.cloned() {
                let came_to = self.came_to(&group).await;
                self.variants.changes(id, |group| {
                    (group.state, group.came_to) = (GroupState::Ready, came_to);
                });
            }
            if !self.waits_for_words(id, now) {
                self.judges(id);
            }
            self.keeps_the_others(id);
            self.lets_the_old_leave(id, now);
        }
        self.tells_what_changed().await;
    }

    pub(super) async fn tells_what_changed(&mut self) {
        for id in std::mem::take(&mut self.variants.changed) {
            self.learns_what_was_said(id);
            self.variants.changed.remove(&id);
            let Some(group) = self.variants.group(id).cloned() else {
                continue;
            };
            let group = self.desk.bus.hidden().variants(Arc::new(group));
            let kept = Arc::clone(&group);
            let kept = self.desk.asks(move |store| store.keep_variants(&kept));
            said(kept.await);
            self.desk.bus.publish(BusEvent::Variants(group));
        }
    }

    pub(in crate::queue) async fn measures_the_plan(&mut self, session: &TaskSession) {
        for step in self.variants.measures(session, &self.plan) {
            let kept = self.desk.asks(move |store| store.keep_plan_step(&step));
            said(kept.await);
        }
    }

    pub(in crate::queue) fn tells_the_variants(&self, outbox: &crate::outbox::Outbox) {
        for group in &self.variants.groups {
            let told = BusEvent::Variants(Arc::new(group.clone()));
            outbox.say(crate::windows::told(&told));
        }
    }

    pub(in crate::queue) async fn hears_of_variants(&mut self, news: News) {
        match news {
            News::Copies(id, taken) => self.has_copies(id, taken),
            News::Weighed(id, no, weight) => self.variants.changes(id, |group| {
                if let Some(variant) = group.variant_mut(no) {
                    variant.proof.size = weight.size;
                    variant.proof.touched = weight.touched;
                    variant.proof.dollars = weight.dollars;
                    variant.proof.looked_at = Some(weight.looked_at);
                }
            }),
            News::Judged(run, verdict) => self.hears_the_judge(run, verdict),
            News::Kept(id, no, kept) => self.was_kept(id, no, kept),
            News::Retired(id, no, how) => self.was_retired(id, no, how, time::now()),
            News::TakenAway(id, no, how) => self.was_taken_away(id, no, how, time::now()),
            News::CameBack(id, no, back) => self.came_back(id, no, back).await,
            News::Forgotten(id, no) => self.was_forgotten(id, no).await,
            News::IsFree(id, no) => drop(self.variants.busy.remove(&(id, no))),
        }
    }
}
