use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub const SESSION_WAITS: &str = "session-waits";

pub fn permission_card(id: EventId) -> ElementId {
    scoped("permission-card", id.to_string())
}

pub fn permission_action(id: EventId, action: &'static str) -> ElementId {
    ElementId::from((scoped("permission", id.to_string()), action))
}

pub fn permission_body(id: EventId) -> ElementId {
    scoped("permission-body", id.to_string())
}

pub fn permission_reason(id: EventId) -> ElementId {
    scoped("permission-reason", id.to_string())
}

pub fn said_back(id: EventId) -> ElementId {
    scoped("said-back", id.to_string())
}

pub fn allowed_command(id: EventId) -> ElementId {
    scoped("allowed-command", id.to_string())
}

pub fn decided_now(id: EventId) -> ElementId {
    scoped("decided-now", id.to_string())
}

pub fn plan_steps(id: EventId) -> ElementId {
    scoped("plan-steps", id.to_string())
}

pub fn plan_step(id: EventId, step: usize) -> ElementId {
    ElementId::from((scoped("plan-step", id.to_string()), step.to_string()))
}

pub fn plan_note(id: EventId, step: usize) -> ElementId {
    ElementId::from((scoped("plan-note", id.to_string()), step.to_string()))
}
