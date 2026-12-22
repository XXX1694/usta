use ade_core::BusEvent;

use super::Engine;

impl Engine {
    pub(super) fn forget(&mut self, event: &BusEvent) {
        self.sessions.retain(|id, live| {
            let gone = match event {
                BusEvent::ProjectRemoved(project) => live.session.project_id == Some(*project),
                BusEvent::SessionDeleted(session) => id == session,
                _ => false,
            };
            if gone {
                live.let_go();
            }
            !gone
        });
    }
}
