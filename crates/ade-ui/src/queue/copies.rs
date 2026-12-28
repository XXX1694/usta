use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{MOST_COPIES, QueueStep, QueueTaskId, QueuedTask, TaskPlace, began_its_copy};

use crate::cockpit::Queued;

pub(super) fn are_all_taken(task: &QueuedTask, queued: &Queued) -> bool {
    let tasks = queued.tasks();
    let has_a_copy = |other: &&Arc<QueuedTask>| {
        other.project_id == task.project_id
            && other.holds_its_copy()
            && other.session_id.is_some()
            && other.step != QueueStep::Preparing
            && began_its_copy(other, tasks).place == TaskPlace::NewCopy
    };
    let with_a_copy = tasks.iter().filter(has_a_copy);
    let copies: HashSet<QueueTaskId> = with_a_copy
        .map(|other| began_its_copy(other, tasks).id)
        .collect();
    copies.len() >= usize::from(MOST_COPIES)
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, QueueDraft, QueueReason, SessionId, time};
    use ade_words::{Tongue, said_in};

    use super::*;
    use crate::queue::reason;

    fn task_of(project: ProjectId, position: u32) -> QueuedTask {
        QueuedTask::new(
            QueueDraft::new(project, "Trip export"),
            position,
            time::now(),
        )
    }

    fn ended_unseen(project: ProjectId, position: u32) -> QueuedTask {
        let mut task = task_of(project, position);
        task.step = QueueStep::Done;
        task.session_id = Some(SessionId::new());
        task
    }

    fn waits_for_room(project: ProjectId) -> QueuedTask {
        let mut task = task_of(project, 99);
        task.reason = Some(QueueReason::NoSpace);
        task
    }

    fn says(task: &QueuedTask, queued: &Queued) -> String {
        said_in(Tongue::English, || reason(task, queued))
    }

    #[test]
    fn a_task_that_waits_for_a_copy_says_so_and_not_that_the_disk_is_full() {
        let project = ProjectId::new();
        let waiting = waits_for_room(project);
        let mut queued = Queued::default();
        for position in 0..u32::from(MOST_COPIES) - 1 {
            queued.takes(Arc::new(ended_unseen(project, position)));
        }
        assert_eq!(says(&waiting, &queued), "needs 15 GB free on this Mac");

        let last = ended_unseen(project, 50);
        queued.takes(Arc::new(last.clone()));
        let told = says(&waiting, &queued);
        assert!(
            told.starts_with("needs a free copy: all 12 are taken"),
            "{told}"
        );

        let mut seen = last;
        seen.seen_at = Some(time::now());
        queued.takes(Arc::new(seen));
        assert_eq!(says(&waiting, &queued), "needs 15 GB free on this Mac");
    }

    #[test]
    fn only_copies_of_the_same_project_that_were_made_are_counted() {
        let (project, other) = (ProjectId::new(), ProjectId::new());
        let waiting = waits_for_room(project);
        let mut queued = Queued::default();
        for position in 0..u32::from(MOST_COPIES) - 1 {
            queued.takes(Arc::new(ended_unseen(project, position)));
        }
        let owner = queued.tasks()[0].id;
        let mut follower = ended_unseen(project, 40);
        follower.place = TaskPlace::SameCopy(owner);
        let mut in_the_main = ended_unseen(project, 41);
        in_the_main.place = TaskPlace::Main;
        let mut preparing = ended_unseen(project, 42);
        preparing.step = QueueStep::Preparing;
        let mut never_began = ended_unseen(project, 43);
        never_began.session_id = None;
        let elsewhere = ended_unseen(other, 44);
        for task in [follower, in_the_main, preparing, never_began, elsewhere] {
            queued.takes(Arc::new(task));
        }
        assert_eq!(says(&waiting, &queued), "needs 15 GB free on this Mac");
    }
}
