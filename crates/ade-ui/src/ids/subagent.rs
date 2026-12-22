use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub fn subagent(id: EventId) -> ElementId {
    scoped("subagent", id.to_string())
}

pub fn subagent_mark(id: EventId) -> ElementId {
    scoped("subagent-mark", id.to_string())
}

pub fn subagent_steps(id: EventId) -> ElementId {
    scoped("subagent-steps", id.to_string())
}

pub fn subagent_report(id: EventId) -> ElementId {
    scoped("subagent-report", id.to_string())
}

pub fn subagent_page(id: EventId) -> ElementId {
    scoped("subagent-page", id.to_string())
}

pub fn subagent_denied(key: EventId) -> ElementId {
    scoped("subagent-denied", key.to_string())
}

pub fn subagent_tally(key: EventId) -> ElementId {
    scoped("subagent-tally", key.to_string())
}
