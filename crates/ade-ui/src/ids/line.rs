use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const LINE: &str = "line-of-work";
pub const LINE_KEYS: &str = "line-of-work-keys";
pub const LINE_TOLD: &str = "line-of-work-told";
pub const EDITS_OF_A_REQUEST: &str = "edits-of-a-request";
pub const EDITS_OF_A_REQUEST_LIST: &str = "edits-of-a-request-list";
pub const EDITS_OF_NOW: &str = "edits-of-now";

pub fn line_on_home(session: SessionId) -> ElementId {
    scoped("line-on-home", session.to_string())
}
