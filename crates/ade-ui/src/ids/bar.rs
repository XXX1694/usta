use gpui_kit::ElementId;

use super::scoped;

pub const BAR: &str = "bar";
pub const BAR_SETTINGS: &str = "bar-settings";
pub const BAR_BRANCH: &str = "bar-branch";
pub const BAR_CHANGES: &str = "bar-changes";
pub const BAR_AGENTS: &str = "bar-agents";
pub const BAR_PLAN: &str = "bar-plan";
pub const BAR_VERSION: &str = "bar-version";
pub const SETTINGS_BAR: &str = "settings-bar";

pub fn bar_figure(cell: &'static str, place: &str) -> ElementId {
    scoped(cell, place.to_owned())
}
