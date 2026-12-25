use std::sync::Arc;

use ade_core::BusEvent;

use super::drive::Drive;
use crate::outbox::Outbox;
use crate::windows::told as in_a_letter;

impl Drive {
    pub(super) fn tells(&self, outbox: &Outbox) {
        let rules = BusEvent::QueueState(Arc::new(self.rules.clone()));
        let tasks = self.tasks.iter().cloned().map(Arc::new);
        let tasks = tasks.map(BusEvent::QueueTask);
        let routines = self.routines.iter().cloned().map(Arc::new);
        let routines = routines.map(BusEvent::QueueRoutine);
        let repairs = self.mends.told();
        let all = std::iter::once(rules).chain(tasks).chain(routines);
        for event in all.chain(repairs) {
            outbox.say(in_a_letter(&event));
        }
    }
}
