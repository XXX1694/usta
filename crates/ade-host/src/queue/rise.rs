use ade_core::{QueueSend, QueueStep, QueuedTask, SendState};
use chrono::{DateTime, TimeDelta, Utc};

const GOES_ON_ALONE_AFTER: TimeDelta = TimeDelta::minutes(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rise {
    Stays,
    Prepares,
    StartsAnew,
    AsksTheTalk,
    WasCut,
    WaitsForItsReset,
    ChecksAgain,
}

pub(crate) fn waits_for_the_person(last_sign: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    last_sign.is_none_or(|last| now - last >= GOES_ON_ALONE_AFTER)
}

pub(crate) fn rises(task: &QueuedTask, send: Option<&QueueSend>) -> Rise {
    let state = send.map(|send| send.state);
    match task.step {
        QueueStep::Waiting => Rise::Stays,
        QueueStep::Preparing => Rise::Prepares,
        QueueStep::Starting => match state {
            Some(SendState::Typed) => Rise::AsksTheTalk,
            Some(SendState::Heard | SendState::ByClaude) => Rise::WasCut,
            Some(SendState::Planned | SendState::GaveUp) | None => Rise::StartsAnew,
        },
        QueueStep::Working | QueueStep::Asked => Rise::WasCut,
        QueueStep::Limited => Rise::WaitsForItsReset,
        QueueStep::Checking => Rise::ChecksAgain,
        QueueStep::Done | QueueStep::Failed | QueueStep::Stopped | QueueStep::Skipped => {
            Rise::Stays
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, QueueDraft, SendWhy, time};

    use super::*;

    fn in_step(step: QueueStep) -> QueuedTask {
        let mut task = QueuedTask::new(QueueDraft::new(ProjectId::new(), "Fix"), 0, time::now());
        task.step = step;
        task
    }

    #[test]
    fn everything_unfinished_finds_its_way_back() {
        let found: Vec<Rise> = QueueStep::ALL
            .into_iter()
            .map(|step| rises(&in_step(step), None))
            .collect();
        assert_eq!(
            found,
            [
                Rise::Stays,
                Rise::Prepares,
                Rise::StartsAnew,
                Rise::WasCut,
                Rise::WasCut,
                Rise::WaitsForItsReset,
                Rise::ChecksAgain,
                Rise::Stays,
                Rise::Stays,
                Rise::Stays,
                Rise::Stays,
            ]
        );
    }

    #[test]
    fn what_was_typed_decides_about_a_start_that_was_cut() {
        let task = in_step(QueueStep::Starting);
        let mut send = task.send(SendWhy::Task, 1, time::now()).unwrap();
        for (state, expected) in [
            (SendState::Planned, Rise::StartsAnew),
            (SendState::Typed, Rise::AsksTheTalk),
            (SendState::Heard, Rise::WasCut),
        ] {
            send.state = state;
            assert_eq!(rises(&task, Some(&send)), expected, "{state:?}");
        }
    }

    #[test]
    fn after_ten_minutes_the_person_decides() {
        let now = time::now();
        let ago = |minutes| Some(now - TimeDelta::minutes(minutes));
        assert!(!waits_for_the_person(ago(9), now));
        assert!(waits_for_the_person(ago(10), now));
        assert!(waits_for_the_person(None, now));
    }
}
