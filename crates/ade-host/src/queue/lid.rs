use std::sync::Arc;

use ade_core::BusEvent;

use super::drive::Drive;

impl Drive {
    pub(super) fn looks_at_the_lid(&mut self) {
        let is_wanted = self.outfit.as_ref().is_some_and(|outfit| outfit.lid_closed);
        let tell = &self.grounds.lid_closed;
        tell.send_if_modified(|known| std::mem::replace(known, is_wanted) != is_wanted);
        let lid = self.grounds.stands.borrow().lid;
        if std::mem::replace(&mut self.rules.lid, lid) != lid {
            let rules = Arc::new(self.rules.clone());
            self.desk.bus.publish(BusEvent::QueueState(rules));
        }
    }
}
