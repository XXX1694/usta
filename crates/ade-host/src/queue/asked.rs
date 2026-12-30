use ade_core::{
    BusEvent, DraftRefused, MOST_LISTED, QueueAsk, QueueDo, QueueDraft, QueueNews, QueueReason,
    QueueStep, QueueTaskId, QueuedTask, TaskAfter, TaskPlace, may_be_removed,
    queue::one_below_another, time,
};
use tokio::task::spawn_blocking;
use uuid::Uuid;

use super::drive::{Drive, said};

pub(super) fn not_kept(error: String) -> DraftRefused {
    said(Err(error));
    DraftRefused::NotKept
}

impl Drive {
    pub(super) fn next_position(&self) -> u32 {
        let next = self.tasks.iter().map(|task| task.position + 1).max();
        next.unwrap_or_default()
    }

    pub(super) async fn placed(&self, mut draft: QueueDraft) -> QueueDraft {
        let root = self.roots.get(&draft.project_id).cloned();
        let Some(root) = root.filter(|_| draft.place == TaskPlace::NewCopy) else {
            return draft;
        };
        let may_be_copied = spawn_blocking(move || ade_git::has_commits(&root)).await;
        if matches!(may_be_copied, Ok(false)) {
            draft.place = TaskPlace::Main;
        }
        draft
    }

    pub(super) async fn puts_in(
        &mut self,
        task: QueuedTask,
        request: Uuid,
    ) -> Result<(), DraftRefused> {
        let kept = self
            .desk
            .asks(move |store| store.put_in_the_queue(&task, request));
        let task = kept.await.map_err(not_kept)?;
        self.is_now(task);
        Ok(())
    }

    async fn puts_in_together(
        &mut self,
        drafts: Vec<QueueDraft>,
        request: Uuid,
    ) -> Result<(), DraftRefused> {
        if drafts.is_empty() || drafts.len() > MOST_LISTED {
            return Err(DraftRefused::Empty);
        }
        let mut placed = Vec::with_capacity(drafts.len());
        for draft in drafts {
            draft.fits(None, &self.tasks)?;
            placed.push(self.placed(draft).await);
        }
        let added = one_below_another(placed, self.next_position(), time::now());
        let kept = added.clone();
        let written = self
            .desk
            .asks(move |store| store.put_together_in_the_queue(&kept, request));
        if written.await.map_err(not_kept)? {
            added.into_iter().for_each(|task| self.is_now(task));
        }
        Ok(())
    }

    async fn keeps(&mut self, task: QueuedTask) -> Result<(), DraftRefused> {
        let kept = task.clone();
        let written = self
            .desk
            .asks(move |store| store.keep_queued(&[kept], None, None));
        written.await.map_err(not_kept)?;
        self.is_now(task);
        Ok(())
    }

    async fn edits(&mut self, id: QueueTaskId, draft: QueueDraft) -> Result<(), DraftRefused> {
        let known = self.task(id).cloned().ok_or(DraftRefused::Unknown)?;
        draft.fits(Some(id), &self.tasks)?;
        self.keeps(known.changed(draft, time::now())).await
    }

    async fn puts_before(
        &mut self,
        id: QueueTaskId,
        before: Option<QueueTaskId>,
    ) -> Result<(), DraftRefused> {
        let mut order: Vec<QueueTaskId> = self.tasks.iter().map(|task| task.id).collect();
        order.sort_by_key(|id| self.task(*id).map(|task| (task.position, task.created_at)));
        order.retain(|other| *other != id);
        let at = before.and_then(|before| order.iter().position(|other| *other == before));
        order.insert(at.unwrap_or(order.len()), id);
        let kept = order.clone();
        let written = self.desk.asks(move |store| store.put_in_order(&kept));
        written.await.map_err(not_kept)?;
        for (position, id) in (0..).zip(order) {
            if let Some(mut task) = self.task(id).cloned()
                && task.position != position
            {
                task.position = position;
                self.is_now(task);
            }
        }
        Ok(())
    }

    pub(super) async fn takes_out(&mut self, id: QueueTaskId) -> Result<(), DraftRefused> {
        may_be_removed(id, &self.tasks)?;
        let gone = self
            .desk
            .asks(move |store| store.take_out_of_the_queue(id))
            .await;
        gone.map_err(not_kept)?;
        self.tasks.retain(|task| task.id != id);
        self.desk.bus.publish(BusEvent::QueueTaskRemoved(id));
        Ok(())
    }

    async fn starts_now(&mut self, id: QueueTaskId) -> Result<(), DraftRefused> {
        let known = self.task(id).filter(|task| task.step.may_be_changed());
        let Some(mut task) = known.cloned() else {
            return Ok(());
        };
        (task.after, task.reason) = (TaskAfter::Now, None);
        self.keeps(task).await
    }

    async fn stops(&mut self, id: QueueTaskId) {
        self.is_stopped(id, QueueReason::Person).await;
    }

    pub(super) async fn is_stopped(&mut self, id: QueueTaskId, why: QueueReason) {
        let stopped = self.moves(id, QueueNews::StoppedBy(why)).await;
        if let Some(session) = stopped.and_then(|stopped| stopped.task.session_id) {
            self.settles(session, None);
        }
    }

    pub(super) async fn has_seen(&mut self, seen: &[QueueTaskId]) {
        for id in seen {
            let Some(mut task) = self.task(*id).filter(|task| task.step.is_over()).cloned() else {
                continue;
            };
            task.seen_at = Some(time::now());
            let kept = task.clone();
            said(
                self.desk
                    .asks(move |store| store.keep_queued(&[kept], None, None))
                    .await,
            );
            self.is_now(task);
        }
    }

    pub(super) async fn puts_aside_who_works(&mut self) {
        let is_at_work = |task: &&QueuedTask| {
            let step = task.step;
            task.started_at.is_some() && !step.is_over() && step != QueueStep::Limited
        };
        let at_work = self.tasks.iter().filter(is_at_work);
        for id in at_work.map(|task| task.id).collect::<Vec<_>>() {
            self.moves(id, QueueNews::IsPutAside).await;
        }
    }

    async fn spends_the_reserve(&mut self) {
        let now = time::now();
        let resets = self.plan.iter().filter_map(|seen| seen.resets_at);
        self.rules.spends_until = resets.filter(|reset| *reset > now).min();
        self.keeps_the_rules().await;
    }

    pub(super) async fn is_asked(&mut self, ask: QueueAsk) -> Result<(), DraftRefused> {
        match ask.wants {
            QueueDo::Add(draft) => {
                draft.fits(None, &self.tasks)?;
                let draft = self.placed(draft).await;
                let task = QueuedTask::new(draft, self.next_position(), time::now());
                self.puts_in(task, ask.request).await?;
            }
            QueueDo::Several(drafts) => self.puts_in_together(drafts, ask.request).await?,
            QueueDo::Edit(id, draft) => {
                let draft = self.placed(draft).await;
                self.edits(id, draft).await?;
            }
            QueueDo::Move { task, before } => self.puts_before(task, before).await?,
            QueueDo::Remove(id) => self.takes_out(id).await?,
            QueueDo::Start(id) => self.starts_now(id).await?,
            QueueDo::Stop(id) => self.stops(id).await,
            QueueDo::StopAll => {
                let all: Vec<QueueTaskId> = self.tasks.iter().map(|task| task.id).collect();
                for id in all {
                    self.stops(id).await;
                }
            }
            QueueDo::Again(id) => {
                let known = self.task(id).ok_or(DraftRefused::Unknown)?;
                if let Some(task) = known.once_more(self.next_position(), time::now()) {
                    self.puts_in(task, ask.request).await?;
                }
            }
            QueueDo::Pause => {
                (self.rules.paused, self.rules.why) = (true, None);
                self.keeps_the_rules().await;
            }
            QueueDo::WaitForThePerson => {
                if self.tasks.iter().any(|task| !task.step.is_over()) {
                    (self.rules.paused, self.rules.why) = (true, None);
                    self.keeps_the_rules().await;
                    self.puts_aside_who_works().await;
                }
            }
            QueueDo::Resume => {
                (self.rules.paused, self.rules.why) = (false, None);
                self.keeps_the_rules().await;
            }
            QueueDo::SpendReserve => self.spends_the_reserve().await,
            QueueDo::KeepReserve => {
                self.rules.spends_until = None;
                self.keeps_the_rules().await;
            }
            QueueDo::Set { at_once, reserve } => {
                self.rules = self.rules.clone().set(at_once, reserve);
                self.keeps_the_rules().await;
            }
            QueueDo::Seen(seen) => self.has_seen(&seen).await,
            QueueDo::Variants(wants) => {
                self.is_asked_of_variants(ask.request, wants).await?;
            }
            QueueDo::Routine(wants) => self.is_asked_for_a_routine(wants, ask.request).await?,
        }
        Ok(())
    }
}
