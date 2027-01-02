use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub const QA_CARD: &str = "qa-card";
pub const QA_RESULT: &str = "qa-result";
pub const QA_MORE: &str = "qa-more";
pub const QA_STEPS: &str = "qa-steps";

pub fn qa_capture(id: EventId) -> ElementId {
    scoped("qa-capture", id.to_string())
}

pub fn qa_words(id: EventId) -> ElementId {
    scoped("qa-words", id.to_string())
}

pub fn qa_step(id: EventId) -> ElementId {
    scoped("qa-step", id.to_string())
}
