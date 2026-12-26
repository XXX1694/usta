use std::sync::Arc;
use std::time::Duration;

use ade_core::{Cause, QueueReason, QueueStep, QueuedTask, Trouble, time};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::task::spawn_blocking;
use tokio::time::Instant;

use super::Word;
use super::drive::Drive;

const FELT_EVERY: Duration = Duration::from_secs(10);
const TRIED_AFTER: TimeDelta = TimeDelta::minutes(10);

#[derive(Default)]
pub(crate) struct Network {
    lost_at: Option<DateTime<Utc>>,
    asked_at: Option<Instant>,
    is_tried: bool,
}

impl Network {
    pub(super) fn holds_back(&self, now: DateTime<Utc>) -> bool {
        self.lost_at.is_some_and(|at| now - at < TRIED_AFTER)
    }

    pub(super) fn one_goes_on(&mut self, now: DateTime<Utc>) {
        if self.lost_at.is_some() {
            (self.lost_at, self.is_tried) = (Some(now), true);
        }
    }

    pub(super) fn was_felt(&mut self, is_there: bool) {
        if is_there {
            *self = Self::default();
        }
    }

    pub(super) fn somebody_worked(&mut self, at: DateTime<Utc>) {
        let is_answered = self.is_tried && self.lost_at.is_some_and(|lost| at > lost);
        self.was_felt(is_answered);
    }

    fn is_lost_at(&mut self, now: DateTime<Utc>) {
        *self = Self {
            lost_at: Some(now),
            ..Self::default()
        };
    }
}

fn lost_it(task: &QueuedTask) -> bool {
    let (is_offline, is_again) = match &task.reason {
        Some(QueueReason::Fault(cause)) => (*cause == Cause::Offline, false),
        Some(QueueReason::CrashAgain(cause)) => (*cause == Cause::Offline, true),
        _ => (false, false),
    };
    is_offline && (is_again || task.step == QueueStep::Limited)
}

impl Drive {
    pub(super) fn feels_the_network(&mut self) {
        let network = &mut self.network;
        if network.lost_at.is_none() {
            return;
        }
        let was_just_asked = network.asked_at.is_some_and(|at| at.elapsed() < FELT_EVERY);
        if was_just_asked {
            return;
        }
        network.asked_at = Some(Instant::now());
        let (feels, own) = (Arc::clone(&self.grounds.feels), self.own.clone());
        tokio::spawn(async move {
            let is_there = spawn_blocking(move || feels()).await.unwrap_or(false);
            let _ = own.send(Word::Feels(is_there));
        });
    }

    pub(super) fn may_have_lost_the_network(&mut self, task: &QueuedTask) {
        let session = task.session_id.and_then(|id| self.sessions.get(&id));
        let trouble = session.and_then(|session| session.trouble.as_ref());
        let is_a_middleman = trouble.is_some_and(Trouble::is_behind_a_middleman);
        if lost_it(task) && !is_a_middleman {
            self.network.is_lost_at(time::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_that_stays_silent_lets_one_task_try() {
        let begun = time::now();
        let after = |minutes| begun + TimeDelta::minutes(minutes);
        let mut network = Network::default();
        assert!(!network.holds_back(begun));
        network.is_lost_at(begun);
        network.somebody_worked(after(1));
        assert!(network.holds_back(after(9)), "an old answer proves nothing");
        assert!(!network.holds_back(after(10)));
        network.one_goes_on(after(10));
        assert!(network.holds_back(after(11)), "one at a time");
        network.somebody_worked(after(12));
        assert!(!network.holds_back(after(12)), "it works again");
        network.is_lost_at(after(20));
        network.was_felt(false);
        assert!(network.holds_back(after(21)));
        network.was_felt(true);
        assert!(!network.holds_back(after(21)));
    }
}
