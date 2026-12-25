use std::sync::Arc;

use ade_core::{
    BusEvent, DraftRefused, Folder, GroupState, QueueReason, QueueStep, QueueTaskId, SessionChange,
    TaskSession, VariantGroup, VariantGroupId, VariantsDo, VariantsDraft, WhyStays, time,
};
use tokio::task::spawn_blocking;
use uuid::Uuid;

use super::Back;
use crate::queue::drive::{Drive, said};

impl Drive {
    pub(in crate::queue) async fn is_asked_of_variants(
        &mut self,
        request: Uuid,
        wants: VariantsDo,
    ) -> Result<(), DraftRefused> {
        match wants {
            VariantsDo::Add(draft) => self.tries_several_ways(request, *draft).await,
            VariantsDo::Take { group, no } => self.takes(group, no).await,
            VariantsDo::TakeNone(group) | VariantsDo::Remove(group) => self.takes_none(group).await,
            VariantsDo::Rethink(group) => self.thinks_again(group),
            VariantsDo::SnapAgain { group, page } => {
                let known = self.variants.group(group);
                let known = known.filter(|group| group.state == GroupState::Ready);
                let is_judged = known.ok_or(DraftRefused::NotToBeTaken)?.is_judged;
                self.stops_judging(group);
                self.begins_to_judge(group, page, !is_judged);
                Ok(())
            }
            VariantsDo::TakeAway { group, no } => {
                self.is_lost_and_free(group, no)?;
                self.takes_away(group, no);
                Ok(())
            }
            VariantsDo::LeaveToThePerson { group, no } => {
                self.is_lost_and_free(group, no)?;
                self.variants.changes(group, |group| {
                    if let Some(variant) = group.variant_mut(no) {
                        variant.folder = Folder::WithThePerson;
                    }
                });
                Ok(())
            }
        }
    }

    fn is_lost_and_free(&self, id: VariantGroupId, no: u8) -> Result<(), DraftRefused> {
        let known = self.variants.group(id).filter(|it| it.is_decided());
        let is_lost = known.is_some_and(|it| it.others().any(|other| other.no == no));
        match is_lost && !self.variants.busy.contains(&(id, no)) {
            true => Ok(()),
            false => Err(DraftRefused::NotToBeTaken),
        }
    }

    async fn tries_several_ways(
        &mut self,
        request: Uuid,
        draft: VariantsDraft,
    ) -> Result<(), DraftRefused> {
        draft.fits()?;
        let id = VariantGroupId::from_uuid(request);
        if self.variants.group(id).is_some() {
            return Ok(());
        }
        let root = self.roots.get(&draft.project_id).cloned();
        let root = root.ok_or(DraftRefused::NothingToCopy)?;
        let stand = spawn_blocking(move || ade_git::stand(&root)).await;
        let stand = stand.ok().and_then(Result::ok).flatten();
        let stand = stand.ok_or(DraftRefused::NothingToCopy)?;
        let base = (stand.commit, stand.branch);
        let (group, tasks) = VariantGroup::of(id, &draft, base, self.next_position(), time::now());
        let kept = (group.clone(), tasks.clone());
        let begun = self
            .desk
            .asks(move |store| store.begin_variants(&kept.0, &kept.1));
        match begun.await {
            Ok(true) => {}
            Ok(false) => return Ok(()),
            Err(error) => {
                said(Err(error));
                return Ok(());
            }
        }
        self.variants.groups.push(group.clone());
        self.desk.bus.publish(BusEvent::Variants(Arc::new(group)));
        for task in tasks {
            self.is_now(task);
        }
        Ok(())
    }

    async fn ends_the_others(&mut self, id: VariantGroupId, taken: Option<u8>) {
        let Some(group) = self.variants.group(id) else {
            return;
        };
        let others = group.variants.iter().filter(|it| Some(it.no) != taken);
        let others: Vec<QueueTaskId> = others.map(|variant| variant.task).collect();
        for task in others {
            if self.task(task).is_some_and(|it| !it.step.is_over()) {
                self.is_stopped(task, QueueReason::Person).await;
            }
            self.ends_the_agent(task);
        }
    }

    async fn decides(&mut self, id: VariantGroupId, taken: Option<u8>) {
        self.stops_judging(id);
        self.ends_the_others(id, taken).await;
        let was_kept = taken.and_then(|no| self.variants.group(id)?.variant(no)?.kept.clone());
        if let Some(no) = taken.filter(|_| was_kept.is_some()) {
            self.no_longer_keeps(id, no);
        }
        let at = time::now();
        self.variants.changes(id, |group| {
            group.takes(taken, at);
            if let Some(chosen) = taken.and_then(|no| group.variant_mut(no)) {
                (chosen.kept, chosen.folder) = (None, Folder::Here);
            }
        });
        let tasks = self.variants.group(id).map(|group| {
            let tasks = group.variants.iter().map(|variant| variant.task);
            tasks.collect::<Vec<_>>()
        });
        self.has_seen(&tasks.unwrap_or_default()).await;
    }

    async fn takes(&mut self, id: VariantGroupId, no: u8) -> Result<(), DraftRefused> {
        let known = self.variants.group(id).and_then(|group| group.variant(no));
        let variant = known.ok_or(DraftRefused::NotToBeTaken)?;
        let is_busy = self.variants.busy.contains(&(id, no));
        let is_nothing = matches!(variant.course.step, QueueStep::Skipped);
        if !variant.course.step.is_over() || is_busy || is_nothing {
            return Err(DraftRefused::NotToBeTaken);
        }
        if let Folder::Gone(_) = variant.folder {
            let kept = variant.kept.clone().ok_or(DraftRefused::NotToBeTaken)?;
            self.brings_back(id, no, kept);
            return Ok(());
        }
        self.decides(id, Some(no)).await;
        Ok(())
    }

    pub(super) async fn came_back(
        &mut self,
        id: VariantGroupId,
        no: u8,
        back: Result<Back, String>,
    ) {
        self.variants.busy.remove(&(id, no));
        let session = self.variants.group(id).and_then(|group| group.variant(no));
        let session = session.map(|variant| variant.session);
        match back {
            Ok(back) => {
                if let Some(session) = session.and_then(|id| self.sessions.get(&id).cloned()) {
                    let mut moved = TaskSession::clone(&session);
                    moved.slot = Some(back.slot);
                    let moved = SessionChange::Root(back.root).on(&moved).unwrap_or(moved);
                    let moved = Arc::new(moved);
                    self.sessions.insert(moved.id, Arc::clone(&moved));
                    self.desk.bus.publish(BusEvent::Session(moved));
                }
                self.decides(id, Some(no)).await;
            }
            Err(why) => self.variants.changes(id, |group| {
                if let Some(variant) = group.variant_mut(no) {
                    variant.folder = Folder::Stays(WhyStays::Failed(why));
                }
            }),
        }
    }

    async fn takes_none(&mut self, id: VariantGroupId) -> Result<(), DraftRefused> {
        let open = self.variants.group(id).filter(|it| it.chosen.is_none());
        let group = open.ok_or(DraftRefused::NotToBeTaken)?;
        let mut steps = group.variants.iter().map(|variant| variant.course.step);
        let has_begun = group.has_copies || !steps.all(|step| step == QueueStep::Waiting);
        if has_begun || self.variants.taking.contains(&id) {
            self.decides(id, None).await;
            return Ok(());
        }
        let tasks: Vec<QueueTaskId> = group.variants.iter().map(|it| it.task).collect();
        self.forgets_the_group(id).await;
        for task in tasks {
            let _ = self.takes_out(task).await;
        }
        Ok(())
    }

    fn thinks_again(&mut self, id: VariantGroupId) -> Result<(), DraftRefused> {
        let mut is_open = false;
        self.variants
            .changes(id, |group| is_open = group.thinks_again());
        match is_open {
            true => Ok(()),
            false => Err(DraftRefused::NotToBeTaken),
        }
    }
}
