use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const LOOK_CURTAIN: &str = "look-curtain";
pub const LOOK_RIGHT: &str = "look-right";
pub const LOOK_FIX: &str = "look-fix";
pub const LOOK_ALL: &str = "look-all";
pub const LOOK_LANES: &str = "look-lanes";
pub const LOOK_LARGE: &str = "look-large";
pub const LOOK_CLOSE: &str = "look-close";
pub const LOOK_BACK: &str = "look-back";
pub const LOOK_ON: &str = "look-on";
pub const LOOK_WORDS: &str = "look-words";

pub fn looks_line(session: SessionId) -> ElementId {
    scoped("looks-line", session.to_string())
}
