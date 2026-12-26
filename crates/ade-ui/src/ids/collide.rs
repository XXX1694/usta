use ade_core::{ProjectId, SessionId};
use gpui_kit::ElementId;

use super::scoped;

pub const HOME_COLLISION: &str = "home-collision";
pub const HOME_UNSAVED: &str = "home-unsaved";
pub const HOME_UNSAVED_LINE: &str = "home-unsaved-line";

fn of_both(name: &'static str, [one, other]: [SessionId; 2]) -> ElementId {
    scoped(name, format!("{one}-{other}"))
}

pub fn collision(both: [SessionId; 2]) -> ElementId {
    of_both("collision", both)
}

pub fn collision_line(both: [SessionId; 2]) -> ElementId {
    of_both("collision-line", both)
}

pub fn collision_open(both: [SessionId; 2]) -> ElementId {
    of_both("collision-open", both)
}

pub fn collision_warn(both: [SessionId; 2]) -> ElementId {
    of_both("collision-warn", both)
}

pub fn collision_hide(both: [SessionId; 2]) -> ElementId {
    of_both("collision-hide", both)
}

pub fn collision_file(both: [SessionId; 2], path: &str) -> ElementId {
    ElementId::from((of_both("collision-file", both), path.to_owned()))
}

pub fn also_changes(path: &str) -> ElementId {
    scoped("also-changes", path.to_owned())
}

pub fn sent_nowhere(project: ProjectId) -> ElementId {
    scoped("sent-nowhere", project.to_string())
}

pub fn sent_nowhere_line(project: ProjectId) -> ElementId {
    scoped("sent-nowhere-line", project.to_string())
}
