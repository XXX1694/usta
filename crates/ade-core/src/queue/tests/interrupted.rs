use chrono::TimeDelta;

use super::*;

#[test]
fn a_turn_the_person_stopped_is_no_end_and_nobody_goes_on_in_their_place() {
    let begun = time::now();
    let at = begun + TimeDelta::minutes(5);
    for step in [QueueStep::Working, QueueStep::Asked, QueueStep::Checking] {
        let stopped = in_step(step).meets(QueueNews::Interrupted, at).unwrap();
        let waits = stopped.task;
        assert_eq!((waits.step, stopped.sends), (QueueStep::Asked, None));
        assert_eq!(waits.reason, Some(QueueReason::Person));
        assert_eq!((waits.changed_at, waits.ended_at), (at, None));
        assert!(!AfterRule::Any.is_met_by(waits.step), "the next one waits");
        assert!(waits.meets(QueueNews::IsPutAside, at).is_err());

        let went_on = waits.meets(QueueNews::Answered, at).unwrap().task;
        assert_eq!((went_on.step, went_on.reason), (QueueStep::Working, None));

        let left = QueueNews::Fell(Cause::Crashed { code: 0 });
        let left = waits.meets(left, at).unwrap();
        assert_eq!((left.task.step, left.sends), (QueueStep::Stopped, None));
        assert_eq!(left.task.reason, Some(QueueReason::Person));
    }
}
