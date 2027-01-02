use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub fn call_state(id: EventId) -> ElementId {
    scoped("call-state", id.to_string())
}

pub fn call_whole(id: EventId) -> ElementId {
    scoped("call-whole", id.to_string())
}

pub fn row_parts(id: EventId) -> ElementId {
    scoped("row-parts", id.to_string())
}
