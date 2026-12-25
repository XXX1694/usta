use gpui_kit::ElementId;

use super::scoped;

pub const SETTINGS_USAGE: &str = "settings-usage";
pub const SETTINGS_USAGE_CHAPTER: &str = "settings-usage-chapter";
pub const SETTINGS_LED: &str = "settings-led";
pub const SETTINGS_USTA_CHAPTER: &str = "settings-usta-chapter";
pub const SETTINGS_USAGE_DAYS: &str = "settings-usage-days";
pub const SETTINGS_USAGE_TOLD: &str = "settings-usage-told";

pub fn usage_row(list: &'static str, key: String) -> ElementId {
    scoped(list, key)
}

pub fn usage_silent(agent: &str) -> ElementId {
    scoped("usage-silent", agent.to_owned())
}
