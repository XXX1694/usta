use std::sync::Arc;
use std::time::Duration;

use ade_core::{Cause, QueueReason, QueueStep, QueuedTask};
use tokio::task::spawn_blocking;
use tokio::time::Instant;

use super::Word;
use super::drive::Drive;

const FELT_EVERY: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(crate) struct Network {
    was_lost: bool,
    asked_at: Option<Instant>,
}

impl Network {
    pub(super) fn is_lost(&self) -> bool {
        self.was_lost
    }

    pub(super) fn was_felt(&mut self, is_there: bool) {
        self.was_lost &= !is_there;
    }
}

fn lost_it(task: &QueuedTask) -> bool {
    let is_offline = task.reason == Some(QueueReason::Fault(Cause::Offline));
    task.step == QueueStep::Limited && is_offline
}

impl Drive {
    pub(super) fn feels_the_network(&mut self) {
        let network = &mut self.network;
        if !network.was_lost {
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
        if lost_it(task) {
            (self.network.was_lost, self.network.asked_at) = (true, None);
        }
    }
}
