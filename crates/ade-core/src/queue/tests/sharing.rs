use super::*;
use crate::ids::QueueTaskId;

fn beside(owner: &QueuedTask) -> QueuedTask {
    let draft = QueueDraft {
        place: TaskPlace::SameCopy(owner.id),
        after: TaskAfter::Task(owner.id, AfterRule::Good),
        ..owner.draft()
    };
    QueuedTask::new(draft, owner.position + 1, time::now())
}

#[test]
fn a_copy_belongs_to_the_task_that_began_it() {
    let first = in_step(QueueStep::Done);
    let second = beside(&first);
    let third = beside(&second);
    let alone = waiting();
    let all = [first, second, third, alone];
    let begun_by = |at: usize| began_its_copy(&all[at], &all).id;
    assert_eq!([0, 1, 2].map(begun_by), [all[0].id; 3]);
    assert_eq!(begun_by(3), all[3].id);
    let (rest, second) = (&all[2..3], &all[1]);
    assert_eq!(began_its_copy(&rest[0], rest).id, rest[0].id);
    assert_eq!(began_its_copy(second, &all[1..2]).id, second.id);
}

#[test]
fn a_copy_somebody_still_comes_to_is_kept_also_when_its_task_was_seen() {
    let mut first = in_step(QueueStep::Done);
    first.seen_at = Some(time::now());
    let own = first.session_id.unwrap();
    assert!(keep_their_copies(std::slice::from_ref(&first)).is_empty());
    let mut all = [first.clone(), beside(&first)];
    assert_eq!(keep_their_copies(&all), [own], "the second still waits");
    (all[1].step, all[1].seen_at) = (QueueStep::Skipped, Some(time::now()));
    assert!(keep_their_copies(&all).is_empty());
}

#[test]
fn a_copy_is_counted_once_for_its_project_while_somebody_holds_it() {
    let (shop, other) = (ProjectId::new(), ProjectId::new());
    let of = |project: ProjectId, step: QueueStep| QueuedTask {
        project_id: project,
        ..in_step(step)
    };
    let working = of(shop, QueueStep::Working);
    let unseen = of(shop, QueueStep::Done);
    let mut seen = of(shop, QueueStep::Done);
    seen.seen_at = Some(time::now());
    let mut awaited = seen.clone();
    (awaited.id, awaited.session_id) = (QueueTaskId::new(), Some(SessionId::new()));
    let comes_to_it = QueuedTask {
        session_id: None,
        ..beside(&awaited)
    };
    let in_the_main = of(shop, QueueStep::Asked);
    let failed_early = of(shop, QueueStep::Failed);
    let mut shares = beside(&working);
    (shares.step, shares.session_id) = (QueueStep::Working, Some(SessionId::new()));
    let elsewhere = of(other, QueueStep::Working);
    let slots = [
        (working.session_id, 0),
        (unseen.session_id, 1),
        (seen.session_id, 2),
        (awaited.session_id, 3),
        (shares.session_id, 0),
        (elsewhere.session_id, 0),
    ];
    let slot_of = |task: &QueuedTask| {
        let mut known = slots.iter();
        Some(known.find(|(id, _)| *id == task.session_id)?.1)
    };
    let all = [
        working,
        unseen,
        seen,
        awaited,
        comes_to_it,
        in_the_main,
        failed_early,
        shares,
        elsewhere,
        waiting(),
    ];
    let held = copies_held(&all, slot_of);
    assert_eq!(held.get(&shop), Some(&3), "{held:?}");
    assert_eq!(held.get(&other), Some(&1), "{held:?}");
}

#[test]
fn a_task_tells_whether_a_copy_was_made_for_it() {
    let failed_with = |why: QueueReason| QueuedTask {
        reason: Some(why),
        ..in_step(QueueStep::Failed)
    };
    let text = || "the branch exists".to_owned();
    for step in QueueStep::ALL {
        let came_that_far = !matches!(
            step,
            QueueStep::Waiting | QueueStep::Preparing | QueueStep::Skipped
        );
        assert_eq!(in_step(step).got_a_copy(), came_that_far, "{step:?}");
    }
    for never in [
        QueueReason::Copy(text()),
        QueueReason::Hooks(text()),
        QueueReason::NoSpace,
        QueueReason::FolderGone,
    ] {
        assert!(!failed_with(never.clone()).got_a_copy(), "{never:?}");
    }
    for later in [QueueReason::Setup(text()), QueueReason::NotHeard] {
        assert!(failed_with(later.clone()).got_a_copy(), "{later:?}");
    }
    let mut elsewhere = in_step(QueueStep::Done);
    elsewhere.place = TaskPlace::Main;
    assert!(!elsewhere.got_a_copy());
    elsewhere.place = TaskPlace::SameCopy(QueueTaskId::new());
    assert!(!elsewhere.got_a_copy());
    let mut never_began = in_step(QueueStep::Stopped);
    never_began.session_id = None;
    assert!(!never_began.got_a_copy());
}
