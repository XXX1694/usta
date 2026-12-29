use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};

use crate::offscreen;

pub(super) fn with_more(mut events: Vec<BusEvent>) -> Vec<BusEvent> {
    let Some(more) = offscreen::pretended_crowd() else {
        return events;
    };
    let living: Vec<Arc<TaskSession>> = events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Session(session) => Some(Arc::clone(session)),
            _ => None,
        })
        .collect();
    let like = living.iter().cycle().take(more);
    for (at, like) in like.enumerate() {
        let mut one = TaskSession::clone(like);
        one.id = SessionId::new();
        one.title = format!("{} {}", like.title, at + 2);
        (one.slot, one.branch) = (None, None);
        one.project_root = like.project_root.join(one.id.to_string());
        (one.attention, one.agent_status) = (None, AgentStatus::Working);
        events.push(BusEvent::Session(Arc::new(one)));
    }
    events
}
