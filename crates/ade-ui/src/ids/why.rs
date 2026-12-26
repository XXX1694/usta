use gpui_kit::ElementId;

use super::scoped;

pub const WHY: &str = "why";
pub const WHY_ASKED: &str = "why-asked";
pub const WHY_SAID: &str = "why-said";
pub const WHY_CHECKED: &str = "why-checked";
pub const WHY_NOTE: &str = "why-note";
pub const WHY_SWITCH: &str = "why-switch";
pub const WHY_TABS: &str = "why-tabs";
pub const WHY_GROUPS: &str = "why-groups";

pub fn why_group(at: usize) -> ElementId {
    scoped("why-group", at.to_string())
}
