use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession};

#[derive(Debug, Default)]
pub(super) struct FirstTasks(HashMap<SessionId, String>);

impl FirstTasks {
    pub(super) fn learn(&mut self, session: SessionId, title: String) {
        self.0.insert(session, title);
    }

    pub(super) fn stamp(&mut self, heard: &mut Arc<TaskSession>) {
        if heard.titled_by_its_task {
            self.0
                .entry(heard.id)
                .or_insert_with(|| heard.title.clone());
            return;
        }
        let still_waits = heard.prompt.is_empty() && self.0.get(&heard.id) == Some(&heard.title);
        if still_waits {
            Arc::make_mut(heard).titled_by_its_task = true;
        }
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.0.remove(&session);
    }
}
