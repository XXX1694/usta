use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub const DECISION_TITLE: &str = "decision-title";
pub const DECISION_WHAT: &str = "decision-what";
pub const DECISION_WHY: &str = "decision-why";
pub const DECISION_REPLACES: &str = "decision-replaces";
pub const DECISION_SAVE: &str = "decision-save";
pub const DECISION_CANCEL: &str = "decision-cancel";
pub const DECISION_NOTE: &str = "decision-note";

pub fn decision_mark(event: EventId) -> ElementId {
    scoped("decision-mark", event.to_string())
}
