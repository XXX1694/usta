use std::time::Duration;

use ade_core::SessionChange;
use tokio::time::timeout;

use super::Host;
use crate::clerk::Errand;
use crate::launch::is_an_agent;
use crate::wire::When;

impl Host {
    pub(super) fn lets_everyone_go(&self) {
        let seen = self.seats.seen().into_iter();
        let agents = seen.filter(|it| it.ended.is_none() && is_an_agent(&it.about));
        for session in agents.filter_map(|it| it.session) {
            self.clerk
                .takes(Errand::Settles(session, SessionChange::LetGo));
        }
    }

    fn has_nobody(&self) -> bool {
        let guests = self.guests.as_ref();
        self.seats.live().is_empty() && guests.is_none_or(|guests| guests.is_empty())
    }

    pub(super) async fn is_told_to_stop(&self) {
        let mut wants = self.wants_to_stop.subscribe();
        loop {
            let changed = self.seats.changes.notified();
            let now = *wants.borrow_and_update();
            match now {
                Some(When::Now) => return,
                Some(When::WhenIdle) if self.has_nobody() => return,
                _ => {}
            }
            tokio::select! {
                () = changed => {}
                _ = wants.changed() => {}
            }
        }
    }

    pub(super) async fn is_idle_for(&self, idle: Duration) {
        let mut windows = self.windows.subscribe();
        loop {
            let changed = self.seats.changes.notified();
            let is_empty = *windows.borrow_and_update() == 0 && !self.seats.is_anybody_left();
            let anything = async {
                tokio::select! {
                    () = changed => {}
                    _ = windows.changed() => {}
                }
            };
            if !is_empty {
                anything.await;
            } else if timeout(idle, anything).await.is_err() {
                return;
            }
        }
    }
}
