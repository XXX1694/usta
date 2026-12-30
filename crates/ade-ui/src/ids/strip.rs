use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const WINDOW_STRIP: &str = "window-strip";
pub const STRIP_HOME: &str = "strip-home";
pub const STRIP_NEWER: &str = "strip-newer";
pub const STRIP_PROJECTS: &str = "strip-projects";
pub const STRIP_PILLS: &str = "strip-pills";
pub const STRIP_PLATE: &str = "strip-plate";
pub const STRIP_NEW_SESSION: &str = "strip-new-session";
pub const STRIP_MORE: &str = "strip-more";
pub const STRIP_MORE_WAITS: &str = "strip-more-waits";
pub const STRIP_LIMITS: &str = "strip-limits";
pub const STRIP_SEARCH: &str = "strip-search";
pub const STRIP_PANEL: &str = "strip-panel";
pub const STRIP_ROOM: &str = "strip-room";
pub const PROJECTS_POPOVER: &str = "projects-popover";
pub const PROJECTS_SCRIM: &str = "projects-scrim";
pub const PROJECTS_COMMITS: &str = "projects-commits";
pub const PROJECTS_FILES: &str = "projects-files";
pub const HOME_TIP: &str = "home-tip";
pub const HOME_WAITS_TOLD: &str = "home-waits-told";

pub fn pill(id: SessionId) -> ElementId {
    scoped("pill", id.to_string())
}

pub fn pill_in_more(id: SessionId) -> ElementId {
    scoped("pill-in-more", id.to_string())
}

pub fn pill_fell(id: SessionId) -> ElementId {
    scoped("pill-fell", id.to_string())
}

pub fn pill_fell_in_more(id: SessionId) -> ElementId {
    scoped("pill-fell-in-more", id.to_string())
}

pub fn pill_waits(id: SessionId) -> ElementId {
    scoped("pill-waits", id.to_string())
}

pub fn pill_waits_in_more(id: SessionId) -> ElementId {
    scoped("pill-waits-in-more", id.to_string())
}

pub fn pill_words(id: SessionId) -> ElementId {
    scoped("pill-words", id.to_string())
}
