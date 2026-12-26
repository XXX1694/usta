use ade_core::{
    BusEvent, DraftRefused, ProjectId, QueueReason, QueueStep, QueueTaskId, QueuedTask, Routine,
    RoutineDo, RoutineDraft, RoutineId, TaskCheck, time,
};
use chrono::{DateTime, Local, Utc};
use tokio::task::spawn_blocking;
use uuid::Uuid;

use super::asked::not_kept;
use super::drive::Drive;

impl Drive {
    pub(super) fn has_a_routine(&self) -> bool {
        self.routines.iter().any(|routine| routine.is_on)
    }

    pub(super) fn next_call(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let all = self.routines.iter();
        all.filter_map(|routine| routine.next(now, &Local)).min()
    }

    fn still_goes(&self, id: RoutineId) -> bool {
        let mut own = self.tasks.iter().filter(|task| task.is_called_by(id));
        own.any(|task| !task.step.is_over())
    }

    pub(super) async fn puts_in_what_is_due(&mut self, now: DateTime<Utc>) {
        for id in self.routines.iter().map(|it| it.id).collect::<Vec<_>>() {
            self.comes_due(id, now).await;
        }
    }

    async fn comes_due(&mut self, id: RoutineId, now: DateTime<Utc>) {
        let Some(routine) = self.routine(id) else {
            return;
        };
        if routine.is_ahead_of_the_clock(now) {
            let routine = routine.dealt_with(now);
            let _ = self.keeps_the_routine(routine, Vec::new()).await;
            return;
        }
        let Some(called) = routine.called(now, &Local, self.still_goes(id)) else {
            return;
        };
        let routine = routine.clone();
        let mut tasks = Vec::new();
        for (due, why) in &called.skipped {
            tasks.push(self.skipped_run(&routine, why, *due, now));
        }
        let skipped: Vec<QueueTaskId> = tasks.iter().map(|task| task.id).collect();
        if let Some(due) = called.runs {
            let draft = self.placed(routine.draft.task.clone()).await;
            tasks.push(routine.puts(draft, due, self.next_position(), now));
        }
        let is_kept = self.keeps_the_routine(routine.dealt_with(now), tasks);
        if is_kept.await.is_ok() {
            for id in skipped {
                self.tells_the_morning(id).await;
            }
        }
    }

    fn skipped_run(
        &self,
        routine: &Routine,
        why: &QueueReason,
        due: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> QueuedTask {
        let mut own = self.tasks.iter().filter(|it| it.is_called_by(routine.id));
        let known = own.find_map(|task| task.skipped_once_more(why, due));
        known.unwrap_or_else(|| routine.skips(why.clone(), due, self.next_position(), now))
    }

    fn routine(&self, id: RoutineId) -> Option<&Routine> {
        self.routines.iter().find(|routine| routine.id == id)
    }

    async fn keeps_the_routine(
        &mut self,
        routine: Routine,
        tasks: Vec<QueuedTask>,
    ) -> Result<(), DraftRefused> {
        let kept = (routine.clone(), tasks.clone());
        let written = self
            .desk
            .asks(move |store| store.keep_routine(&kept.0, &kept.1));
        written.await.map_err(not_kept)?;
        let told = BusEvent::QueueRoutine(routine.clone().into());
        self.desk.bus.publish(told);
        match self.routines.iter_mut().find(|it| it.id == routine.id) {
            Some(known) => *known = routine,
            None => self.routines.push(routine),
        }
        for task in tasks {
            self.is_now(task);
        }
        Ok(())
    }

    async fn holds_a_key(&self, draft: &RoutineDraft) -> bool {
        let mut words = draft.task.text.clone();
        if let TaskCheck::Own(line) = &draft.task.check {
            words.push('\n');
            words.push_str(line);
        }
        if self.desk.bus.hidden().veiled(&words).is_some() {
            return true;
        }
        let Some(root) = self.roots.get(&draft.task.project_id).cloned() else {
            return false;
        };
        let seeks = move || ade_git::secrets_of(&root).veiled(&words).is_some();
        spawn_blocking(seeks).await.unwrap_or(false)
    }

    async fn may_be_kept(&self, draft: &RoutineDraft) -> Result<(), DraftRefused> {
        draft.fits()?;
        match self.holds_a_key(draft).await {
            true => Err(DraftRefused::HoldsAKey),
            false => Ok(()),
        }
    }

    async fn takes_back_what_waits(&mut self, id: RoutineId) {
        let own = self.tasks.iter().filter(|task| task.is_called_by(id));
        let waiting = own.filter(|task| task.step == QueueStep::Waiting);
        for task in waiting.map(|task| task.id).collect::<Vec<_>>() {
            if let Err(why) = self.takes_out(task).await {
                tracing::debug!(%why, "a run of a schedule stays in the queue");
            }
        }
    }

    pub(super) async fn is_asked_for_a_routine(
        &mut self,
        wants: RoutineDo,
        request: Uuid,
    ) -> Result<(), DraftRefused> {
        let now = time::now();
        let known = |drive: &Self, id| drive.routine(id).cloned().ok_or(DraftRefused::Unknown);
        match wants {
            RoutineDo::Add(draft) => {
                let id = RoutineId::from_uuid(request);
                if self.routine(id).is_none() {
                    self.may_be_kept(&draft).await?;
                    let routine = Routine::new(id, draft, now);
                    self.keeps_the_routine(routine, Vec::new()).await?;
                }
            }
            RoutineDo::Edit(id, draft) => {
                let routine = known(self, id)?;
                self.may_be_kept(&draft).await?;
                let routine = routine.changed(draft, now);
                self.keeps_the_routine(routine, Vec::new()).await?;
            }
            RoutineDo::Turn(id, is_on) => {
                let routine = known(self, id)?;
                if routine.is_on != is_on {
                    let routine = routine.turned(is_on, now);
                    self.keeps_the_routine(routine, Vec::new()).await?;
                }
                if !is_on {
                    self.takes_back_what_waits(id).await;
                }
            }
            RoutineDo::RunNow(id) => {
                let routine = known(self, id)?;
                if self.still_goes(id) {
                    return Err(DraftRefused::StillGoes);
                }
                let draft = self.placed(routine.draft.task.clone()).await;
                let task = routine.puts(draft, now, self.next_position(), now);
                self.puts_in(task, request).await?;
            }
            RoutineDo::Remove(id) => {
                let gone = self.desk.asks(move |store| store.forget_routine(id));
                gone.await.map_err(not_kept)?;
                self.takes_back_what_waits(id).await;
                self.routines.retain(|routine| routine.id != id);
                self.desk.bus.publish(BusEvent::QueueRoutineRemoved(id));
            }
        }
        Ok(())
    }

    pub(super) fn forgets_the_routines_of(&mut self, project: ProjectId) {
        let gone = self.routines.extract_if(.., |it| it.project() == project);
        for routine in gone {
            let told = BusEvent::QueueRoutineRemoved(routine.id);
            self.desk.bus.publish(told);
        }
    }

    pub(super) async fn sees_what_it_repeats(&mut self, id: QueueTaskId) {
        let done = self.task(id).filter(|task| task.step == QueueStep::Done);
        let Some(call) = done.and_then(|task| task.call) else {
            return;
        };
        let is_older = |task: &&QueuedTask| {
            task.id != id && task.is_called_by(call.routine) && task.seen_at.is_none()
        };
        let older: Vec<(QueueTaskId, QueueStep)> = self
            .tasks
            .iter()
            .filter(is_older)
            .map(|task| (task.id, task.step))
            .collect();
        if older.is_empty() {
            return;
        }
        let mornings = self.desk.asks(|store| store.mornings()).await;
        let mornings = mornings.unwrap_or_default();
        let has_nothing_to_keep = |id: QueueTaskId| {
            let mut own = mornings.iter().filter(|morning| morning.task == id);
            own.any(|morning| morning.left_only_words())
        };
        let seen: Vec<QueueTaskId> = older
            .into_iter()
            .filter(|(id, step)| match step {
                QueueStep::Skipped => true,
                QueueStep::Done => has_nothing_to_keep(*id),
                _ => false,
            })
            .map(|(id, _)| id)
            .collect();
        self.has_seen(&seen).await;
    }
}
