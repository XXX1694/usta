use chrono::TimeDelta;

use super::super::*;
use super::in_step;
use crate::ids::{ProjectId, QueueTaskId};
use crate::time;

#[test]
fn a_draft_is_held_to_what_can_be_done() {
    let project = ProjectId::new();
    let at = time::now();
    let draft = QueueDraft::new(project, "Tidy up");
    let mut first = QueuedTask::new(draft.clone(), 0, at);
    let second = QueuedTask::new(
        QueueDraft {
            after: TaskAfter::Task(first.id, AfterRule::Good),
            place: TaskPlace::SameCopy(first.id),
            ..draft.clone()
        },
        1,
        at,
    );
    let tasks = [first.clone(), second.clone()];
    let refused = |draft: QueueDraft, id| draft.fits(id, &tasks).err();
    let after = |id| TaskAfter::Task(id, AfterRule::Any);
    assert_eq!(second.draft().fits(Some(second.id), &tasks), Ok(()));
    let empty = QueueDraft::new(project, " \n");
    assert_eq!(refused(empty, None), Some(DraftRefused::Empty));
    let circle = QueueDraft {
        after: after(second.id),
        ..draft.clone()
    };
    assert_eq!(refused(circle.clone(), None), None);
    assert_eq!(refused(circle, Some(first.id)), Some(DraftRefused::Circle));
    let unknown = QueueDraft {
        after: after(QueueTaskId::new()),
        ..draft.clone()
    };
    assert_eq!(refused(unknown, None), Some(DraftRefused::Unknown));
    let elsewhere = QueueDraft {
        place: TaskPlace::SameCopy(first.id),
        ..draft.clone()
    };
    let told = refused(elsewhere.clone(), None);
    assert_eq!(told, Some(DraftRefused::NotAfterItsCopy));
    let foreign = QueueDraft {
        project_id: ProjectId::new(),
        after: after(first.id),
        ..elsewhere
    };
    assert_eq!(refused(foreign, None), Some(DraftRefused::OtherProject));
    let nothing = QueueDraft {
        check: TaskCheck::Own(String::new()),
        ..draft.clone()
    };
    assert_eq!(refused(nothing, None), Some(DraftRefused::NoCheck));

    assert_eq!(may_be_removed(first.id, &tasks), Err(DraftRefused::Awaited));
    assert_eq!(may_be_removed(second.id, &tasks), Ok(()));
    first.step = QueueStep::Working;
    let begun = [first.clone()];
    assert_eq!(draft.fits(Some(first.id), &begun), Err(DraftRefused::Begun));
    assert_eq!(may_be_removed(first.id, &begun), Err(DraftRefused::Begun));
}

#[test]
fn a_task_put_again_is_a_new_one_that_knows_the_old() {
    let mut old = in_step(QueueStep::Failed);
    (old.mended, old.resets) = (true, 4);
    let again = old.once_more(7, time::now()).unwrap();
    assert_ne!(again.id, old.id);
    assert_eq!((again.again_of, again.position), (Some(old.id), 7));
    assert_eq!(
        (again.mended, again.resets, again.session_id),
        (false, 0, None)
    );
    assert!(
        in_step(QueueStep::Working)
            .once_more(1, time::now())
            .is_none()
    );
    assert!(!AfterRule::Good.is_met_by(QueueStep::Failed));
    assert!(AfterRule::Any.is_met_by(QueueStep::Failed));
    assert!(!AfterRule::Any.is_met_by(QueueStep::Working));
}

#[test]
fn of_two_numbers_for_one_window_the_larger_counts_until_the_reset() {
    let now = time::now();
    let hour = TimeDelta::hours(1);
    let seen = |used, resets_at, seen_at| PlanSeen {
        window: PlanWindow::FiveHour,
        used,
        resets_at: Some(resets_at),
        seen_at,
    };
    let first = seen(85, now + hour, now);
    let near = now + hour + TimeDelta::minutes(4);
    let same = first
        .clone()
        .learns(seen(60, near, now + TimeDelta::minutes(9)));
    assert_eq!(same.used, 85);
    assert_eq!(same.used_at(now + hour * 2), 0, "the window is over");
    let next = same.learns(seen(3, now + hour * 6, now + hour * 2));
    assert_eq!(next.used, 3);
    let late = next.clone().learns(seen(90, now + hour, now + hour * 3));
    assert_eq!(late, next, "an old window says nothing about the new one");
}
