use gpui_kit::ElementId;

use super::TITLE_WAITING;

pub const SESSION_WON: &str = "session-won";

pub fn title_waiting_count() -> ElementId {
    ElementId::NamedChild(ElementId::from(TITLE_WAITING).into(), "count".into())
}
