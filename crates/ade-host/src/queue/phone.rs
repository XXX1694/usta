use ade_core::{PhoneLack, PhoneLink, QueuedTask, SessionId, TaskSession};

use super::drive::Drive;

impl Drive {
    pub(super) fn notes_that_the_phone_is_away(&mut self, task: &QueuedTask, id: SessionId) {
        let phone = self.outfit.as_ref().map(|outfit| &outfit.phone);
        let lack = phone.filter(|phone| phone.is_wanted(task.phone));
        if let Some(lack) = lack.and_then(|phone| phone.lack.clone()) {
            self.without_a_phone.insert(id, lack);
        }
    }

    pub(super) fn learns_of_the_phone(&mut self, session: &TaskSession) {
        match &session.phone.link {
            PhoneLink::Refused { lack } => {
                self.without_a_phone.insert(session.id, lack.clone());
            }
            PhoneLink::On { .. } => {
                self.without_a_phone.remove(&session.id);
            }
            _ => {}
        }
    }

    pub(super) fn why_without_a_phone(&self, task: &QueuedTask) -> Option<PhoneLack> {
        self.without_a_phone.get(&task.session_id?).cloned()
    }
}
