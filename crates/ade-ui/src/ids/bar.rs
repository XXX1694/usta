use gpui_kit::ElementId;

use super::scoped;

pub const BAR: &str = "bar";
pub const BAR_SETTINGS: &str = "bar-settings";
pub const BAR_FAULT: &str = "bar-fault";
pub const BAR_BRANCH: &str = "bar-branch";
pub const BAR_CHANGES: &str = "bar-changes";
pub const BAR_CHECKS: &str = "bar-checks";
pub const BAR_PR: &str = "bar-pr";
pub const BAR_CONTEXT: &str = "bar-context";
pub const BAR_SERVER: &str = "bar-server";
pub const BAR_PLACE: &str = "bar-place";
pub const BAR_SERVICES: &str = "bar-services";
pub const BAR_PORT: &str = "bar-port";
pub const BAR_QUEUE: &str = "bar-queue";
pub const BAR_AGENTS: &str = "bar-agents";
pub const BAR_PLAN: &str = "bar-plan";
pub const BAR_VERSION: &str = "bar-version";
pub const BAR_POPOVER: &str = "bar-popover";
pub const BAR_COMPACT: &str = "bar-compact";
pub const BAR_ADD_CHECKS: &str = "bar-add-checks";
pub const SETTINGS_BAR: &str = "settings-bar";
pub const SETTINGS_FORM_ON_SAVE: &str = "settings-form-on-save";

pub fn bar_figure(cell: &'static str, place: &str) -> ElementId {
    scoped(cell, place.to_owned())
}
