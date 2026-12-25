use ade_core::ProjectId;
use gpui_kit::ElementId;

use super::scoped;

pub const ERRAND: &str = "errand";
pub const ERRAND_CLOSE: &str = "errand-close";
pub const TRUST_COMMANDS: &str = "trust-commands";
pub const GROUND: &str = "ground";
pub const GIT: &str = "git";
pub const HISTORY: &str = "history";
pub const HISTORY_COPIED: &str = "history-copied";
pub const DEVICE: &str = "device";
pub const SERVER: &str = "server";
pub const STRIP: &str = "strip";
pub const STRIP_ADVICE: &str = "strip-advice";
pub const STRIP_CLOSE: &str = "strip-close";
pub const WORKTREE: &str = "worktree";
pub const GROUND_IN_LIST: &str = "ground-in-list";
pub const GROUND_ON_HOME: &str = "ground-on-home";

pub fn fault(place: &str) -> ElementId {
    scoped("fault", place.to_owned())
}

pub fn fault_sign(place: &str) -> ElementId {
    scoped("fault-sign", place.to_owned())
}

pub fn fault_main(place: &str) -> ElementId {
    scoped("fault-main", place.to_owned())
}

pub fn fault_also(place: &str) -> ElementId {
    scoped("fault-also", place.to_owned())
}

pub fn fault_details(place: &str) -> ElementId {
    scoped("fault-details", place.to_owned())
}

pub fn fault_command(place: &str) -> ElementId {
    scoped("fault-command", place.to_owned())
}

pub fn fault_raw(place: &str) -> ElementId {
    scoped("fault-raw", place.to_owned())
}

pub fn fault_copy(place: &str) -> ElementId {
    scoped("fault-copy", place.to_owned())
}

pub fn home_mend(id: ProjectId) -> ElementId {
    scoped("home-mend", id.to_string())
}
