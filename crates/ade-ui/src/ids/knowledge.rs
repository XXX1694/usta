use ade_project::KitKind;
use gpui_kit::ElementId;

use super::scoped;

pub const KNOWLEDGE_LIST: &str = "knowledge-list";
pub const KNOWLEDGE_WHOLE: &str = "knowledge-whole";
pub const KNOWLEDGE_STRIP: &str = "knowledge-strip";
pub const KNOWLEDGE_LAST: &str = "knowledge-last";
pub const KNOWLEDGE_REMARK: &str = "knowledge-remark";
pub const KNOWLEDGE_BACK: &str = "knowledge-back";
pub const KNOWLEDGE_TEXT: &str = "knowledge-text";
pub const KNOWLEDGE_SAVE: &str = "knowledge-save";
pub const KNOWLEDGE_THEIRS: &str = "knowledge-theirs";
pub const KNOWLEDGE_MINE: &str = "knowledge-mine";
pub const KNOWLEDGE_DROP: &str = "knowledge-drop";
pub const KNOWLEDGE_NOTE: &str = "knowledge-note";

pub fn knowledge_tools(kind: KitKind) -> &'static str {
    match kind {
        KitKind::Agent => "knowledge-tools-agents",
        KitKind::Skill => "knowledge-tools-skills",
    }
}

pub fn knowledge_row(name: &str) -> ElementId {
    scoped("knowledge-row", name.to_owned())
}

pub fn knowledge_entry(name: &str) -> ElementId {
    scoped("knowledge-entry", name.to_owned())
}

pub fn knowledge_remove(name: &str) -> ElementId {
    scoped("knowledge-remove", name.to_owned())
}

pub fn knowledge_share(name: &'static str) -> ElementId {
    scoped("knowledge-share", name.to_owned())
}
