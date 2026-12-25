use std::sync::Arc;

use ade_core::{
    BusEvent, DraftRefused, QueueAsk, QueueDo, QueueRules, QueueTaskId, QueuedTask, SessionId,
};
use ade_host::Link;
use ade_host::wire::Outfit;
use gpui_kit::{AppContext as _, Context, Subscription, Task};

use super::Cockpit;
use crate::prefs::AppPrefs;

#[derive(Debug, Default)]
pub struct Queued {
    tasks: Vec<Arc<QueuedTask>>,
    rules: Arc<QueueRules>,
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

    pub(super) fn keep_their_copies(&self) -> impl Iterator<Item = SessionId> {
        let held = self.tasks.iter().filter(|task| task.holds_its_copy());
        held.filter_map(|task| task.session_id)
    }

    pub(super) fn hears(&mut self, event: &BusEvent) -> bool {
        match event {
            BusEvent::QueueTask(task) => {
                self.tasks.retain(|known| known.id != task.id);
                self.tasks.push(Arc::clone(task));
                self.tasks
                    .sort_by_key(|task| (task.position, task.created_at, task.id));
            }
            BusEvent::QueueTaskRemoved(id) => self.tasks.retain(|known| known.id != *id),
            BusEvent::QueueState(rules) => self.rules = Arc::clone(rules),
            _ => return false,
        }
        true
    }
}

#[derive(Default)]
pub(super) struct AtTheHost {
    host: Option<Arc<Link>>,
    outfit: Option<Outfit>,
    _prefs: Option<Subscription>,
}

impl Cockpit {
    pub fn queue_lives_at(&mut self, host: Arc<Link>, cx: &mut Context<Self>) {
        self.at_the_host = AtTheHost {
            host: Some(host),
            outfit: None,
            _prefs: Some(cx.observe_global::<AppPrefs>(Self::gives_the_outfit)),
        };
        self.gives_the_outfit(cx);
    }

    pub(super) fn gives_the_outfit(&mut self, cx: &mut Context<Self>) {
        let Some(host) = &self.at_the_host.host else {
            return;
        };
        let Some(worktrees) = self.worktrees_home() else {
            return;
        };
        let outfit = self.terminals.read(cx).outfit(worktrees, cx);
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
        let Some(host) = self.at_the_host.host.clone() else {
            return Task::ready(None);
        };
        let ask = QueueAsk::new(wants);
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
