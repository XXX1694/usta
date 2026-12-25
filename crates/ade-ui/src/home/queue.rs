mod add;
mod head;
mod task;

use std::sync::Arc;

use ade_core::{QueueStep, QueuedTask, SessionId};
use gpui_kit::{App, Entity};

use self::head::Top;
use self::task::Line;
use super::leaf::Leaf;
use super::sections::{Fold, Item};
use crate::cockpit::Cockpit;
use crate::tokens::home;

pub(super) use add::add_task;
pub(super) use head::Top as QueueTop;
pub(super) use task::Line as QueueLine;

fn stands_here(task: &QueuedTask, cockpit: &Cockpit) -> bool {
    let is_told_as_a_session = || {
        let session = task.session_id.and_then(|id| cockpit.state().session(id));
        session.is_some_and(|session| !session.archived)
    };
    match task.step {
        QueueStep::Waiting | QueueStep::Preparing | QueueStep::Limited => true,
        step => !step.is_over() && !is_told_as_a_session(),
    }
}

pub(super) fn tells_of(session: SessionId, cockpit: &Cockpit) -> bool {
    let mut tasks = cockpit.state().queue().tasks().iter();
    tasks.any(|task| task.session_id == Some(session) && task.step == QueueStep::Limited)
}

fn may_begin(cockpit: &Cockpit) -> bool {
    cockpit.is_at_a_host() && !cockpit.state().projects().is_empty()
}

pub(super) fn listed(cockpit: &Cockpit) -> Vec<Arc<QueuedTask>> {
    let tasks = cockpit.state().queue().tasks().iter();
    tasks
        .filter(|task| stands_here(task, cockpit))
        .cloned()
        .collect()
}

pub(super) fn items(cockpit: &Entity<Cockpit>, leaf: Leaf, is_open: bool, cx: &App) -> Vec<Item> {
    let view = cockpit.read(cx);
    let tasks = listed(view);
    let all = tasks.len();
    if all == 0 && !may_begin(view) {
        return Vec::new();
    }
    let rest = all.saturating_sub(home::TASKS_AT_ONCE);
    let shown = match is_open {
        true => all,
        false => home::TASKS_AT_ONCE,
    };
    let mut items = vec![Item::QueueTop(Top::of(view, all > 0))];
    let lines = tasks.into_iter().take(shown).enumerate();
    items.extend(lines.map(|(at, task)| Item::Task(Line::of(&task, (at + 1, all), leaf, view))));
    items.extend((rest > 0).then(|| Item::More(Fold::Queue, (!is_open).then_some(rest))));
    items.push(Item::AddTask);
    items
}
