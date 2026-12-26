use std::path::Path;
use std::sync::Arc;

use ade_core::{
    BusEvent, Cause, Facts, Morning, PlanWindow, Proof, QueueRun, QueueTaskId, TaskSession, time,
};
use ade_git::is_private;
use tokio::task::spawn_blocking;

use super::drive::{Drive, said};
use crate::outbox::Outbox;
use crate::windows::told as in_a_letter;

fn private_files_of(proofs: &[Proof]) -> Vec<String> {
    let changes = proofs.iter().flat_map(|proof| &proof.changes);
    let mut private: Vec<String> = changes
        .filter(|change| is_private(&change.path))
        .map(|change| change.path.clone())
        .collect();
    private.sort_unstable();
    private.dedup();
    private
}

fn stands_as_it_did(root: &Path, head: &str) -> bool {
    let is_clean = || ade_git::snapshot(root).is_ok_and(|now| now.is_clean());
    ade_git::stands_at(root).as_deref() == Some(head) && is_clean()
}

impl Drive {
    fn used(&self, window: &PlanWindow) -> Option<u8> {
        let now = time::now();
        let seen = self.plan.iter().find(|seen| seen.window == *window);
        seen.map(|seen| seen.used_at(now))
    }

    pub(super) fn begins_with_the_plan(&self, run: QueueRun) -> QueueRun {
        let mut run = run;
        run.five_hour.from = self.used(&PlanWindow::FiveHour);
        run.weekly.from = self.used(&PlanWindow::Weekly);
        run
    }

    pub(super) async fn closes_the_run(&self, id: QueueTaskId, exit: Option<Cause>) {
        let runs = self.desk.asks(move |store| store.runs_of(id)).await;
        let last = runs.unwrap_or_default().pop();
        let Some(mut run) = last.filter(|run| run.ended_at.is_none()) else {
            return;
        };
        let session = self.sessions.get(&run.session_id);
        run.ended_at = Some(time::now());
        run.exit = exit;
        run.agent_session = session.and_then(|session| session.agent_session.clone());
        let spent = session.and_then(|it| it.spent.as_ref().map(|spent| spent.dollars));
        let before = self.live.get(&id).map_or(0., |live| live.spent_before);
        run.dollars = spent.map(|spent| (spent - before).max(0.));
        run.five_hour.to = self.used(&PlanWindow::FiveHour);
        run.weekly.to = self.used(&PlanWindow::Weekly);
        said(self.desk.asks(move |store| store.keep_run(&run)).await);
    }

    fn was_alone(&self, id: QueueTaskId, own: &TaskSession) -> bool {
        let Some(task) = self.task(id) else {
            return true;
        };
        let began = task.started_at.unwrap_or(task.changed_at);
        let mut others = self.sessions.values().filter(|other| other.id != own.id);
        !others.any(|other| other.is_active() || other.heard_at.is_some_and(|heard| heard >= began))
    }

    pub(super) async fn tells_the_morning(&mut self, id: QueueTaskId) {
        let Some(task) = self.task(id).cloned() else {
            return;
        };
        let session = task.session_id.and_then(|it| self.sessions.get(&it));
        let was_alone = session.is_none_or(|session| self.was_alone(id, session));
        let proofs = task.session_id.and_then(|it| self.proofs.get(&it));
        let proofs = proofs.cloned().unwrap_or_default();
        let private_files = private_files_of(&proofs);
        let without_a_phone = self.why_without_a_phone(&task);
        let left_a_command = self.left_a_command.contains(&id);
        let without_a_base = self.copies.without_a_base.contains(&id);
        let last = task.session_id.and_then(|it| self.said.get(&it));
        let last = last.filter(|last| **last != task.text).cloned();
        let root = session.map(|session| session.project_root.clone());
        let begun = self.copies.heads.get(&id).cloned().zip(root);
        let made = self.desk.asks(move |store| {
            let changed_nothing = begun.is_some_and(|(head, root)| stands_as_it_did(&root, &head));
            let runs = store.runs_of(id)?;
            let facts = Facts {
                runs: &runs,
                proofs,
                private_files,
                was_alone,
                without_a_phone,
                left_a_command,
                without_a_base,
                changed_nothing,
                said: last,
            };
            let morning = Morning::of(&task, facts, time::now());
            store.keep_morning(&morning)?;
            Ok(morning)
        });
        match made.await {
            Ok(morning) => {
                let told = BusEvent::QueueMorning(Arc::new(morning));
                self.desk.bus.publish(told);
            }
            Err(error) => said(Err(error)),
        }
    }

    pub(super) async fn tells_the_mornings(&self, outbox: &Outbox) {
        let store = Arc::clone(&self.desk.store);
        let known = spawn_blocking(move || store.mornings()).await;
        let known = known.ok().and_then(Result::ok).unwrap_or_default();
        let is_news = |morning: &Morning| {
            let task = self.task(morning.task);
            task.is_some_and(|task| task.step.is_over() && task.seen_at.is_none())
        };
        for morning in known.into_iter().filter(is_news) {
            outbox.say(in_a_letter(&BusEvent::QueueMorning(Arc::new(morning))));
        }
    }

    pub(super) async fn catches_up_with_mornings(&mut self) {
        let store = Arc::clone(&self.desk.store);
        let known = spawn_blocking(move || store.mornings()).await;
        let known = known.ok().and_then(Result::ok).unwrap_or_default();
        let owes = |task: &&ade_core::QueuedTask| {
            let has_one = known.iter().any(|morning| morning.task == task.id);
            task.step.is_over() && !has_one
        };
        let owed: Vec<QueueTaskId> = self.tasks.iter().filter(owes).map(|it| it.id).collect();
        for id in owed {
            self.tells_the_morning(id).await;
        }
    }
}
