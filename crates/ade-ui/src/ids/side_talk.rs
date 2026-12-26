use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const SIDE_SHEET: &str = "side-sheet";
pub const SIDE_ANSWERS: &str = "side-answers";
pub const SIDE_FIELD: &str = "side-field";
pub const SIDE_COPY: &str = "side-copy";
pub const SIDE_CLOSE: &str = "side-close";
pub const SIDE_TERMINAL: &str = "side-terminal";

pub fn side_answer(session: SessionId, at: usize) -> ElementId {
    ElementId::from((scoped("side-answer", session.to_string()), at.to_string()))
}
