use ade_core::{QueueReason, QueueRules, QueueStep, QueuedTask, TaskAfter};
use chrono::{DateTime, TimeDelta, Utc};

use crate::awake::Need;

const WORTH_WAITING: TimeDelta = TimeDelta::hours(6);

fn begins_at(task: &QueuedTask) -> Option<DateTime<Utc>> {
    match (task.step, task.after) {
        (QueueStep::Limited, _) => task.continue_at,
        (QueueStep::Waiting, TaskAfter::Time(at)) if task.reason != Some(QueueReason::Late) => {
            Some(at)
        }
        _ => None,
    }
}

fn of_a_task(task: &QueuedTask, rules: &QueueRules, now: DateTime<Utc>) -> Need {
    if matches!(
        task.step,
        QueueStep::Preparing | QueueStep::Starting | QueueStep::Working | QueueStep::Checking
    ) {
        return Need::Works;
    }
    waits_until(begins_at(task), rules, now)
}

fn waits_until(at: Option<DateTime<Utc>>, rules: &QueueRules, now: DateTime<Utc>) -> Need {
    let is_soon = at.is_some_and(|at| at - now <= WORTH_WAITING);
    match is_soon && !rules.paused {
        true => Need::OnlyWhenPlugged,
        false => Need::Nothing,
    }
}

pub(crate) fn need_of(
    (tasks, next_call): (&[QueuedTask], Option<DateTime<Utc>>),
    rules: &QueueRules,
    now: DateTime<Utc>,
) -> Need {
    let needs = tasks.iter().map(|task| of_a_task(task, rules, now));
    needs.fold(waits_until(next_call, rules, now), Need::max)
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, QueueDraft, time};

    use super::*;

    fn in_step(step: QueueStep) -> QueuedTask {
        let draft = QueueDraft::new(ProjectId::new(), "Fix it");
        let mut task = QueuedTask::new(draft, 0, time::now());
        task.step = step;
        task
    }

    #[test]
    fn the_mac_stays_awake_for_work_and_not_for_a_question() {
        let (rules, now) = (QueueRules::default(), time::now());
        for step in QueueStep::ALL {
            let is_work = matches!(
                step,
                QueueStep::Preparing
                    | QueueStep::Starting
                    | QueueStep::Working
                    | QueueStep::Checking
            );
            let expected = match is_work {
                true => Need::Works,
                false => Need::Nothing,
            };
            assert_eq!(
                need_of((&[in_step(step)], None), &rules, now),
                expected,
                "{step:?}"
            );
        }
        assert_eq!(need_of((&[], None), &rules, now), Need::Nothing);
    }

    #[test]
    fn a_reset_or_an_hour_that_is_near_is_waited_for_on_the_mains_only() {
        let (mut rules, now) = (QueueRules::default(), time::now());
        let limited = |hours| {
            let mut task = in_step(QueueStep::Limited);
            task.continue_at = Some(now + TimeDelta::hours(hours));
            task
        };
        let mut at_two = in_step(QueueStep::Waiting);
        at_two.after = TaskAfter::Time(now + TimeDelta::hours(3));
        assert_eq!(
            need_of((&[limited(2)], None), &rules, now),
            Need::OnlyWhenPlugged
        );
        assert_eq!(
            need_of((std::slice::from_ref(&at_two), None), &rules, now),
            Need::OnlyWhenPlugged
        );
        at_two.reason = Some(QueueReason::Late);
        let late = need_of((&[at_two], None), &rules, now);
        assert_eq!(late, Need::Nothing, "it waits for the person now");
        assert_eq!(need_of((&[limited(70)], None), &rules, now), Need::Nothing);
        let both = [limited(2), in_step(QueueStep::Working)];
        assert_eq!(need_of((&both, None), &rules, now), Need::Works);
        rules.paused = true;
        assert_eq!(need_of((&[limited(2)], None), &rules, now), Need::Nothing);
        assert_eq!(
            need_of((&both, None), &rules, now),
            Need::Works,
            "it finishes"
        );
    }

    #[test]
    fn a_schedule_keeps_the_mac_awake_as_a_task_with_an_hour_does() {
        let (mut rules, now) = (QueueRules::default(), time::now());
        let in_hours = |hours| Some(now + TimeDelta::hours(hours));
        assert_eq!(
            need_of((&[], in_hours(5)), &rules, now),
            Need::OnlyWhenPlugged
        );
        assert_eq!(need_of((&[], in_hours(11)), &rules, now), Need::Nothing);
        let works = [in_step(QueueStep::Working)];
        assert_eq!(need_of((&works, in_hours(5)), &rules, now), Need::Works);
        rules.paused = true;
        assert_eq!(need_of((&[], in_hours(5)), &rules, now), Need::Nothing);
    }
}
