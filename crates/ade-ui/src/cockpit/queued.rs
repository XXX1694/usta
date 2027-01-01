use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{
    BusEvent, DraftRefused, LidHold, Morning, QueueAsk, QueueDo, QueueReason, QueueRules,
    QueueStep, QueueTaskId, QueuedTask, Routine, RoutineId, SessionId, TaskAfter,
    keep_their_copies,
};
use ade_host::Link;
use ade_host::wire::Outfit;
use gpui_kit::{AppContext as _, Context, Subscription, Task};

use super::Cockpit;
use super::queue_acts::Leaving;
use super::queue_forecast::Foreseen;
use crate::prefs::AppPrefs;

#[derive(Debug, Default)]
pub struct Queued {
    tasks: Vec<Arc<QueuedTask>>,
    rules: Arc<QueueRules>,
    mornings: HashMap<QueueTaskId, Arc<Morning>>,
    routines: Vec<Arc<Routine>>,
}

impl Queued {
    pub fn tasks(&self) -> &[Arc<QueuedTask>] {
        &self.tasks
    }

    pub fn rules(&self) -> &QueueRules {
        &self.rules
    }

    pub fn task(&self, id: QueueTaskId) -> Option<&Arc<QueuedTask>> {
        self.tasks.iter().find(|task| task.id == id)
    }

    pub fn morning(&self, id: QueueTaskId) -> Option<&Arc<Morning>> {
        self.mornings.get(&id)
    }

    pub fn routines(&self) -> &[Arc<Routine>] {
        &self.routines
    }

    pub fn routine(&self, id: RoutineId) -> Option<&Arc<Routine>> {
        self.routines.iter().find(|routine| routine.id == id)
    }

    pub fn has_a_schedule(&self) -> bool {
        self.routines.iter().any(|routine| routine.is_on)
    }

    fn takes_the_routine(&mut self, routine: Arc<Routine>) {
        self.routines.retain(|known| known.id != routine.id);
        self.routines.push(routine);
        self.routines.sort_by_key(|it| (it.created_at, it.id));
    }

    pub fn unseen(&self) -> impl Iterator<Item = &Arc<QueuedTask>> {
        let is_news = |task: &&Arc<QueuedTask>| task.step.is_over() && task.seen_at.is_none();
        self.tasks.iter().filter(is_news)
    }

    pub fn not_over(&self) -> impl Iterator<Item = &Arc<QueuedTask>> {
        self.tasks.iter().filter(|task| !task.step.is_over())
    }

    pub fn next(&self) -> Option<QueueTaskId> {
        let waits_for_a_place = |task: &&Arc<QueuedTask>| {
            let is_free = matches!(task.reason, None | Some(QueueReason::Places));
            let has_no_term = matches!(task.after, TaskAfter::Now);
            task.step == QueueStep::Waiting && is_free && has_no_term
        };
        self.tasks.iter().find(waits_for_a_place).map(|it| it.id)
    }

    pub fn waiting(&self) -> impl Iterator<Item = &Arc<QueuedTask>> {
        self.tasks
            .iter()
            .filter(|task| task.step == QueueStep::Waiting)
    }

    pub fn goes_on_by_itself(&self) -> usize {
        let goes_on = |task: &&Arc<QueuedTask>| match task.step {
            QueueStep::Waiting | QueueStep::Limited => !self.rules.paused,
            QueueStep::Preparing => true,
            _ => false,
        };
        self.tasks.iter().filter(goes_on).count()
    }

    pub fn has_at_work(&self, session: SessionId) -> bool {
        let is_its = |task: &Arc<QueuedTask>| {
            let has_an_agent = match task.step {
                QueueStep::Preparing => false,
                QueueStep::Asked => !task.was_interrupted(),
                step => step.holds_a_place(),
            };
            task.session_id == Some(session) && has_an_agent
        };
        self.tasks.iter().any(is_its)
    }

    pub(super) fn place_beside(&self, id: QueueTaskId, by: isize) -> Option<Option<QueueTaskId>> {
        let order: Vec<QueueTaskId> = self.waiting().map(|task| task.id).collect();
        let at = order.iter().position(|known| *known == id)?;
        let to = at.checked_add_signed(by).filter(|to| *to < order.len())?;
        let others: Vec<QueueTaskId> = order.into_iter().filter(|known| *known != id).collect();
        Some(others.get(to).copied())
    }

    pub(crate) fn takes(&mut self, task: Arc<QueuedTask>) {
        self.tasks.retain(|known| known.id != task.id);
        self.tasks.push(task);
        self.tasks
            .sort_by_key(|task| (task.position, task.created_at, task.id));
    }

    #[cfg(test)]
    pub(crate) fn with(rules: QueueRules) -> Self {
        Self {
            rules: Arc::new(rules),
            ..Self::default()
        }
    }

    pub(super) fn gives_away(
        &mut self,
        wanted: impl Iterator<Item = QueueTaskId>,
    ) -> Vec<Arc<QueuedTask>> {
        let wanted: Vec<QueueTaskId> = wanted.collect();
        let (given, kept) = std::mem::take(&mut self.tasks)
            .into_iter()
            .partition(|task| wanted.contains(&task.id));
        self.tasks = kept;
        self.mornings.retain(|id, _| !wanted.contains(id));
        given
    }

    pub(super) fn keep_their_copies(&self) -> impl Iterator<Item = SessionId> {
        keep_their_copies(&self.tasks).into_iter()
    }

    pub(crate) fn hears(&mut self, event: &BusEvent) -> bool {
        match event {
            BusEvent::QueueTask(task) => self.takes(Arc::clone(task)),
            BusEvent::QueueTaskRemoved(id) => {
                self.tasks.retain(|known| known.id != *id);
                self.mornings.remove(id);
            }
            BusEvent::QueueMorning(morning) => {
                self.mornings.insert(morning.task, Arc::clone(morning));
            }
            BusEvent::QueueState(rules) => self.rules = Arc::clone(rules),
            BusEvent::QueueRoutine(routine) => self.takes_the_routine(Arc::clone(routine)),
            BusEvent::QueueRoutineRemoved(id) => self.routines.retain(|it| it.id != *id),
            _ => return false,
        }
        true
    }
}

#[derive(Default)]
pub(super) struct AtTheHost {
    host: Option<Arc<Link>>,
    outfit: Option<Outfit>,
    pub(super) leaving: HashMap<QueueTaskId, Task<()>>,
    pub(super) off_the_schedule: HashMap<RoutineId, Leaving>,
    pub(super) unfolds: bool,
    pub(super) lid: LidHold,
    pub(super) foreseen: Foreseen,
    _prefs: Option<Subscription>,
}

impl Cockpit {
    pub fn queue_lives_at(&mut self, host: Arc<Link>, cx: &mut Context<Self>) {
        self.at_the_host = AtTheHost {
            host: Some(host),
            outfit: None,
            leaving: HashMap::new(),
            off_the_schedule: HashMap::new(),
            unfolds: false,
            lid: self.at_the_host.lid,
            foreseen: Foreseen::default(),
            _prefs: Some(cx.observe_global::<AppPrefs>(Self::gives_the_outfit)),
        };
        self.offer_the_phone();
        self.looks_beside_the_phone(cx);
        self.gives_the_outfit(cx);
    }

    pub(super) fn gives_the_outfit(&mut self, cx: &mut Context<Self>) {
        let Some(host) = &self.at_the_host.host else {
            return;
        };
        let Some(worktrees) = self.worktrees_home() else {
            return;
        };
        let phone = self.night_on_the_phone(cx);
        let outfit = self.terminals.read(cx).outfit(worktrees, phone, cx);
        if self.at_the_host.outfit.as_ref() != Some(&outfit) {
            host.wears(outfit.clone());
            self.at_the_host.outfit = Some(outfit);
        }
    }

    pub fn asks_the_queue(
        &self,
        wants: QueueDo,
        cx: &Context<Self>,
    ) -> Task<Option<Result<(), DraftRefused>>> {
        self.asks_the_queue_as(QueueAsk::new(wants), cx)
    }

    pub(super) fn asks_the_queue_as(
        &self,
        ask: QueueAsk,
        cx: &Context<Self>,
    ) -> Task<Option<Result<(), DraftRefused>>> {
        let Some(host) = self.at_the_host.host.clone() else {
            return Task::ready(None);
        };
        cx.background_spawn(async move { host.asks_the_queue(ask).await })
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, QueueDraft, time};

    use super::*;

    fn task(text: &str, position: u32) -> Arc<QueuedTask> {
        let draft = QueueDraft::new(ProjectId::new(), text);
        Arc::new(QueuedTask::new(draft, position, time::now()))
    }

    #[test]
    fn a_task_goes_one_place_up_or_down_and_no_further() {
        let mut queued = Queued::default();
        let all = [task("a", 0), task("b", 1), task("c", 2)];
        all.iter().for_each(|one| queued.takes(Arc::clone(one)));
        let [a, b, c] = all.map(|one| one.id);
        assert_eq!(queued.place_beside(b, -1), Some(Some(a)));
        assert_eq!(queued.place_beside(b, 1), Some(None), "behind the last");
        assert_eq!(queued.place_beside(a, 1), Some(Some(c)));
        assert_eq!(queued.place_beside(a, -1), None);
        assert_eq!(queued.place_beside(c, 1), None);
    }

    #[test]
    fn the_window_knows_the_queue_from_what_its_host_tells() {
        let mut queued = Queued::default();
        let (first, second) = (task("first", 1), task("second", 0));
        for task in [&first, &second, &first] {
            assert!(queued.hears(&BusEvent::QueueTask(Arc::clone(task))));
        }
        let order: Vec<&str> = queued.tasks().iter().map(|it| it.text.as_str()).collect();
        assert_eq!(order, ["second", "first"]);
        assert!(queued.hears(&BusEvent::QueueTaskRemoved(second.id)));
        assert!(queued.task(second.id).is_none());
        let rules = QueueRules::default().set(Some(3), None);
        assert!(queued.hears(&BusEvent::QueueState(Arc::new(rules))));
        assert_eq!(queued.rules().at_once, 3);
        assert!(!queued.hears(&BusEvent::ProjectRemoved(first.project_id)));
    }
}
