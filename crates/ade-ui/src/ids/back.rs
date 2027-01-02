use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub const BACK: &str = "back";
pub const BACK_LIST: &str = "back-list";
pub const BACK_MORE_BELOW: &str = "back-more-below";
pub const BACK_STAYS: &str = "back-stays";
pub const BACK_CHANGED: &str = "back-changed";
pub const BACK_TOLD: &str = "back-told";
pub const BACK_YES: &str = "back-yes";
pub const BACK_WITH_MINE: &str = "back-with-mine";
pub const BACK_CANCEL: &str = "back-cancel";

pub fn back_sign(message: EventId) -> ElementId {
    scoped("back-sign", message.to_string())
}

pub fn back_hour(message: EventId) -> ElementId {
    scoped("back-hour", message.to_string())
}

pub fn back_group(group: &str) -> ElementId {
    scoped("back-group", group.to_owned())
}

pub fn back_more(group: &str) -> ElementId {
    scoped("back-more", group.to_owned())
}

pub fn back_file(group: &str, path: &str) -> ElementId {
    scoped("back-file", format!("{group}-{path}"))
}
