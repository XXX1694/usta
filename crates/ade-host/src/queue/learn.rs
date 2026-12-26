use ade_core::{
    BusEvent, PlanSeen, PlanWindow, Proof, QueuedTask, TaskSession, TraceKind, TracePayload, time,
};

use super::drive::{Drive, said};
use super::line::{Signs, is_a_sign};
use crate::cards::number_of;

impl Drive {
    pub(super) async fn learns(&mut self, event: BusEvent) {
        if let BusEvent::Trace(row) = &event {
            self.variants.hears(row);
        }
        match event {
            BusEvent::Session(session) => {
                self.learns_the_plan(&session).await;
                self.measures_the_plan(&session).await;
                self.learns_of_the_phone(&session);
                self.sessions.insert(session.id, session);
            }
            BusEvent::SessionDeleted(id) => {
                self.variants.session_is_gone(id);
                self.sessions.remove(&id);
                self.cards.remove(&id);
                self.said.remove(&id);
                self.signs.remove(&id);
                self.proofs.remove(&id);
                self.carried.remove(&id);
                self.without_a_phone.remove(&id);
                self.mends.forgets(id);
            }
            BusEvent::Mends(id, ask) => self.mends_are_asked(id, &ask).await,
            BusEvent::Trace(row) if row.kind == TraceKind::Prompt => self.mends_hear_a_prompt(&row),
            BusEvent::Project(project) => {
                self.roots.insert(project.id, project.root.clone());
            }
            BusEvent::ProjectRemoved(id) => {
                self.roots.remove(&id);
                self.variants.project_is_gone(id);
                let (gone, left): (Vec<_>, Vec<_>) = std::mem::take(&mut self.tasks)
                    .into_iter()
                    .partition(|task| task.project_id == id);
                self.tasks = left;
                self.forgets_the_routines_of(id);
                for task in gone {
                    self.desk.bus.publish(BusEvent::QueueTaskRemoved(task.id));
                }
            }
            BusEvent::Proof(proof) => self.keeps_the_proof(Proof::clone(&proof)).await,
            BusEvent::Trace(row) if is_a_sign(&row) => {
                self.network.somebody_worked(row.started_at);
                Signs::learn(&mut self.signs, &row);
            }
            BusEvent::Trace(row) => match number_of(&row) {
                Some((_, true)) => {
                    self.cards.insert(row.session_id, row);
                }
                Some((_, false)) => {
                    self.cards.remove(&row.session_id);
                }
                None => {
                    if let TracePayload::Text { text } = &row.payload {
                        self.said.insert(row.session_id, text.clone());
                    }
                }
            },
            _ => {}
        }
    }

    async fn keeps_the_proof(&mut self, proof: Proof) {
        let is_its = |task: &&QueuedTask| task.session_id == Some(proof.session_id);
        let own = self.tasks.iter().find(is_its);
        let Some((id, is_over)) = own.map(|task| (task.id, task.step.is_over())) else {
            return;
        };
        let proofs = self.proofs.entry(proof.session_id).or_default();
        proofs.retain(|known| known.began_at != proof.began_at);
        proofs.push(proof);
        if is_over {
            self.tells_the_morning(id).await;
        }
    }

    async fn learns_the_plan(&mut self, session: &TaskSession) {
        let Some(plan) = &session.plan else {
            return;
        };
        let now = time::now();
        let told = [
            (
                PlanWindow::FiveHour,
                plan.five_hour_percent,
                plan.five_hour_resets_at,
            ),
            (
                PlanWindow::Weekly,
                plan.weekly_percent,
                plan.weekly_resets_at,
            ),
        ];
        for (window, used, resets_at) in told {
            let Some(used) = used else {
                continue;
            };
            let told = PlanSeen {
                window: window.clone(),
                used,
                resets_at,
                seen_at: now,
            };
            let known = self.plan.iter().position(|seen| seen.window == window);
            let known = known.map(|at| self.plan.swap_remove(at));
            let latest = match known.clone() {
                Some(known) => known.learns(told),
                None => told,
            };
            self.plan.push(latest.clone());
            if known.as_ref().map(|it| (it.used, it.resets_at)) != Some((latest.used, resets_at)) {
                let kept = self.desk.asks(move |store| store.keep_plan_seen(&latest));
                said(kept.await);
            }
        }
    }
}
