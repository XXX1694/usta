use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub fn subagent_spent(key: EventId) -> ElementId {
    scoped("subagent-spent", key.to_string())
}

pub fn crew(lead: EventId) -> ElementId {
    scoped("crew", lead.to_string())
}

pub fn crew_told(lead: EventId) -> ElementId {
    (crew(lead), "told").into()
}

pub fn crew_rows(lead: EventId) -> ElementId {
    scoped("crew-rows", lead.to_string())
}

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
