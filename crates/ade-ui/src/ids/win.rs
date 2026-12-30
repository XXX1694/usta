use gpui_kit::ElementId;

use super::TITLE_WAITING;

pub const SESSION_WON: &str = "session-won";
pub const WINDOW_EDGE: &str = "window-edge";
pub const ISLAND_SIDEBAR: &str = "island-sidebar";
pub const ISLAND_CENTRE: &str = "island-centre";
pub const ISLAND_PANEL: &str = "island-panel";
pub const ISLAND_CHAT: &str = "island-chat";
pub const ISLAND_COMPOSER: &str = "island-composer";
pub const ISLAND_FIELD: &str = "island-field";
pub const ISLAND_ASKED: &str = "island-asked";

pub fn title_waiting_count() -> ElementId {
    ElementId::NamedChild(ElementId::from(TITLE_WAITING).into(), "count".into())
}
