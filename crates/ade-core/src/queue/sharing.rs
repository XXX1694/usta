use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use super::{QueuedTask, TaskPlace};
use crate::ids::{ProjectId, QueueTaskId, SessionId};

pub const MOST_COPIES: u8 = 12;

pub fn began_its_copy<'a, T: Borrow<QueuedTask>>(
    task: &'a QueuedTask,
    tasks: &'a [T],
) -> &'a QueuedTask {
    let mut first = task;
    for _ in tasks {
        let TaskPlace::SameCopy(owner) = first.place else {
            break;
        };
        let mut known = tasks.iter().map(Borrow::<QueuedTask>::borrow);
        let Some(owner) = known.find(|known| known.id == owner) else {
            break;
        };
        first = owner;
    }
    first
}

pub fn keep_their_copies<T: Borrow<QueuedTask>>(tasks: &[T]) -> Vec<SessionId> {
    let all = || tasks.iter().map(Borrow::<QueuedTask>::borrow);
    let begun_by = |task: &QueuedTask| began_its_copy(task, tasks).id;
    let awaited: HashSet<QueueTaskId> = all()
        .filter(|task| matches!(task.place, TaskPlace::SameCopy(_)) && !task.step.is_over())
        .map(begun_by)
        .collect();
    let kept = all().filter(|task| task.holds_its_copy() || awaited.contains(&begun_by(task)));
    kept.filter_map(|task| task.session_id).collect()
}

pub fn copies_held<T: Borrow<QueuedTask>, Copy: Eq + Hash>(
    tasks: &[T],
    copy_of: impl Fn(&QueuedTask) -> Option<Copy>,
) -> HashMap<ProjectId, usize> {
    let kept: HashSet<SessionId> = keep_their_copies(tasks).into_iter().collect();
    let all = tasks.iter().map(Borrow::<QueuedTask>::borrow);
    let keeps_one = |task: &&QueuedTask| task.session_id.is_some_and(|id| kept.contains(&id));
    let held: HashSet<(ProjectId, Copy)> = all
        .filter(keeps_one)
        .filter_map(|task| Some((task.project_id, copy_of(task)?)))
        .collect();
    let mut copies = HashMap::new();
    for (project, _) in held {
        *copies.entry(project).or_default() += 1;
    }
    copies
}
