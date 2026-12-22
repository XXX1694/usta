use ade_core::{ProjectId, SessionId};
use gpui_kit::ElementId;

use super::scoped;

pub const RENAME_NAME: &str = "rename-name";

pub fn session_menu(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("session-menu", id.to_string()), place))
}

pub fn session_more(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("session-more", id.to_string()), place))
}

pub fn home_project_row(id: ProjectId) -> ElementId {
    scoped("home-project-row", id.to_string())
}

pub fn earlier(project: ProjectId, archived: bool) -> ElementId {
    ElementId::from((scoped("earlier", project.to_string()), shelf(archived)))
}

pub fn earlier_more(project: ProjectId, archived: bool) -> ElementId {
    ElementId::from((scoped("earlier-more", project.to_string()), shelf(archived)))
}

fn shelf(archived: bool) -> &'static str {
    if archived { "archived" } else { "ended" }
}

pub fn palette_earlier(id: SessionId) -> ElementId {
    scoped("palette-earlier", id.to_string())
}
