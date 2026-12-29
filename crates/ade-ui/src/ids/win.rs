use gpui_kit::ElementId;

use super::TITLE_WAITING;

pub const SESSION_WON: &str = "session-won";
pub const ISLAND_CENTRE: &str = "island-centre";
pub const ISLAND_PANEL: &str = "island-panel";

pub fn title_waiting_count() -> ElementId {
    ElementId::NamedChild(ElementId::from(TITLE_WAITING).into(), "count".into())
}
