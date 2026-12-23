use std::path::PathBuf;

use ade_core::{BusEvent, GoBack, TaskSession};

use super::keeper::{self, Told};
use super::{Engine, Live};

impl Engine {
    pub(super) fn meet(&mut self, session: &TaskSession) {
        let folder = session.project_root.clone();
        if self.swept.insert(folder.clone()) {
            keeper::sweep(folder);
        }
        self.sessions.insert(session.id, Live::new(session.clone()));
    }

    pub(super) fn go_back(&mut self, wanted: &GoBack) {
        let others_at_work: Vec<PathBuf> = self
            .sessions
            .iter()
            .filter(|(id, live)| **id != wanted.session_id && live.is_at_work())
            .map(|(_, live)| live.session.project_root.clone())
            .collect();
        let teller = self.teller.clone();
        if let Some(live) = self.sessions.get_mut(&wanted.session_id) {
            live.go_back(wanted, others_at_work, &self.bus, teller);
        }
    }

    pub(super) fn learn_of_files(&mut self, told: Told) {
        match told {
            Told::WentBack(session, fact) => {
                if let Some(live) = self.sessions.get_mut(&session) {
                    live.brought_back = Some(fact);
                }
            }
            Told::NotKept(session, reason) => {
                if let Some(live) = self.sessions.get_mut(&session) {
                    live.files_are_not_kept(reason, &self.bus);
                }
            }
        }
    }

    pub(super) fn forget_files(&self, event: &BusEvent) {
        match event {
            BusEvent::SessionDeleted(id) => {
                if let Some(live) = self.sessions.get(id) {
                    keeper::forget(*id, live.session.project_root.clone());
                }
            }
            BusEvent::ProjectRemoved(project) => {
                let gone = self
                    .sessions
                    .iter()
                    .filter(|(_, live)| live.session.project_id == Some(*project));
                for (id, live) in gone {
                    keeper::forget(*id, live.session.project_root.clone());
                }
            }
            _ => {}
        }
    }
}
