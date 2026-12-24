use ade_core::{EventId, SessionId};
use gpui_kit::ElementId;

use super::scoped;

pub const SHELF: &str = "shelf";
pub const SHELF_LANDING: &str = "shelf-landing";
pub const SHOWN_LARGE: &str = "shown-large";
pub const SHOWN_LARGE_PICTURE: &str = "shown-large-picture";
pub const SHOWN_LARGE_CLOSE: &str = "shown-large-close";
pub const SHOWN_LARGE_REVEAL: &str = "shown-large-reveal";
pub const SHOWN_LARGE_BACK: &str = "shown-large-back";
pub const SHOWN_LARGE_ON: &str = "shown-large-on";

pub fn shelf_height(session: SessionId) -> ElementId {
    scoped("shelf-height", session.to_string())
}

pub fn piece(id: u64) -> ElementId {
    ElementId::from(("shelf-piece", id))
}

pub fn piece_remove(id: u64) -> ElementId {
    ElementId::from(("shelf-remove", id))
}

pub fn enclosed(prompt: EventId, at: usize) -> ElementId {
    ElementId::from((scoped("enclosed", prompt.to_string()), at.to_string()))
}
