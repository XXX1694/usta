use std::collections::HashMap;
use std::sync::Arc;

use ade_core::forecast::{Ahead, Ground, OfTheQueue, PlanStep, Prices};
use ade_core::{
    ModelChoice, PlanSeen, PlanUsage, PlanWindow, ProjectId, QueuedTask, Store, TaskAfter, time,
};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;
use super::state::Change;

type Of = (Vec<ProjectId>, usize);

#[derive(Default)]
struct History {
    prices: HashMap<ProjectId, HashMap<ModelChoice, Prices>>,
    steps: Vec<PlanStep>,
    seen: Vec<PlanSeen>,
}

#[derive(Default)]
pub(super) struct Foreseen {
    of: Option<Of>,
    history: Option<History>,
    told: Option<Arc<OfTheQueue>>,
    _reads: Option<Task<()>>,
}

impl History {
    fn read(store: &Store, projects: &[ProjectId]) -> Self {
        let now = time::now();
        let prices = projects.iter().map(|project| {
            let known = store.prices(*project, now);
            (*project, known.unwrap_or_default())
        });
        Self {
            prices: prices.collect(),
            steps: store.plan_steps().unwrap_or_default(),
            seen: store.plan_seen().unwrap_or_default(),
        }
    }

    fn seen_with(&self, plan: Option<PlanUsage>, now: DateTime<Utc>) -> Vec<PlanSeen> {
        let of = |window, used: Option<u8>, resets_at| {
            used.map(|used| PlanSeen {
                window,
                used,
                resets_at,
                seen_at: now,
            })
        };
        let live = plan.map(|plan| {
            let (hours, week) = (plan.five_hour_resets_at, plan.weekly_resets_at);
            [
                of(PlanWindow::FiveHour, plan.five_hour_percent, hours),
                of(PlanWindow::Weekly, plan.weekly_percent, week),
            ]
        });
        let live: Vec<PlanSeen> = live.into_iter().flatten().flatten().collect();
        let is_live = |seen: &&PlanSeen| live.iter().any(|it| it.window == seen.window);
        let kept = self.seen.iter().filter(|seen| !is_live(seen)).cloned();
        kept.chain(live.iter().cloned()).collect()
    }
}

fn begins_at(tasks: &[&Arc<QueuedTask>], now: DateTime<Utc>) -> DateTime<Utc> {
    let begins = tasks.iter().map(|task| match task.after {
        TaskAfter::Time(at) if task.session_id.is_none() => at.max(now),
        _ => now,
    });
    begins.min().unwrap_or(now)
}

impl Cockpit {
    pub fn forecast_of_the_queue(&self) -> Option<&Arc<OfTheQueue>> {
        self.at_the_host.foreseen.told.as_ref()
    }

    pub(super) fn follow_the_forecast(&mut self, changes: &[Change], cx: &mut Context<Self>) {
        let is_about = |change: &Change| matches!(change, Change::Queue | Change::Session(_));
        if changes.contains(&Change::Queue) {
            self.reads_what_tasks_took(cx);
        }
        if changes.iter().any(is_about) {
            self.foresees_the_queue();
        }
    }

    pub(super) fn reads_what_tasks_took(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let queue = self.state.queue();
        let mut projects: Vec<ProjectId> = queue.not_over().map(|task| task.project_id).collect();
        projects.sort_unstable();
        projects.dedup();
        let finished = queue.tasks().len() - queue.not_over().count();
        let of = (projects, finished);
        if of.0.is_empty() || self.at_the_host.foreseen.of.as_ref() == Some(&of) {
            return;
        }
        let projects = of.0.clone();
        let read = cx.background_spawn(async move { History::read(&store, &projects) });
        let reads = cx.spawn(async move |this, cx| {
            let history = read.await;
            this.update(cx, |this, cx| {
                this.at_the_host.foreseen.history = Some(history);
                this.foresees_the_queue();
                cx.notify();
            })
            .ok();
        });
        self.at_the_host.foreseen.of = Some(of);
        self.at_the_host.foreseen._reads = Some(reads);
    }

    fn foresees_the_queue(&mut self) {
        let told = self.foreseen();
        self.at_the_host.foreseen.told = told.map(Arc::new);
    }

    fn foreseen(&self) -> Option<OfTheQueue> {
        let history = self.at_the_host.foreseen.history.as_ref()?;
        let queue = self.state.queue();
        let mut tasks: Vec<&Arc<QueuedTask>> = queue.not_over().collect();
        tasks.sort_by_key(|task| task.session_id.is_none());
        if tasks.is_empty() {
            return None;
        }
        let now = time::now();
        let nothing = HashMap::new();
        let ahead = tasks.iter().map(|task| {
            let session = task.session_id.and_then(|id| self.state.session(id));
            let spent = session.and_then(|session| session.spent.as_ref());
            Ahead {
                id: task.id,
                model: task.model,
                prices: history.prices.get(&task.project_id).unwrap_or(&nothing),
                spent: spent.map_or(0., |spent| spent.dollars),
            }
        });
        let ahead: Vec<Ahead<'_>> = ahead.collect();
        let seen = history.seen_with(self.state.plan(), now);
        let rules = queue.rules();
        let ground = Ground {
            prices: &nothing,
            steps: &history.steps,
            seen: &seen,
            pays_by_key: self.pays_by_key(),
            reserve: match rules.keeps_the_reserve(now) {
                true => rules.reserve,
                false => 0,
            },
            now: begins_at(&tasks, now),
        };
        Some(OfTheQueue::of(&ahead, &ground))
    }
}
