use ade_core::EventId;
use gpui_kit::ElementId;

use super::scoped;

pub const RULE_TEXT: &str = "rule-text";
pub const RULE_FILES: &str = "rule-files";
pub const RULE_SAVE: &str = "rule-save";
pub const RULE_EDIT: &str = "rule-edit";
pub const RULE_NO: &str = "rule-no";
pub const RULE_OPEN: &str = "rule-open";
pub const RULE_DELETE: &str = "rule-delete";
pub const RULE_WHY: &str = "rule-why";
pub const RULE_KEPT: &str = "rule-kept";
pub const RULE_MEETS: &str = "rule-meets";
pub const RULE_FAILED: &str = "rule-failed";
pub const RULE_STRANGERS: &str = "rule-strangers";

pub fn rule_sign(message: EventId) -> ElementId {
    scoped("rule-sign", message.to_string())
}

pub fn rule_mark(key: EventId) -> ElementId {
    scoped("rule-mark", key.to_string())
}

pub fn rule_card(key: EventId) -> ElementId {
    scoped("rule-card", key.to_string())
}
