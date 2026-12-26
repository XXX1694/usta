use super::*;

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
