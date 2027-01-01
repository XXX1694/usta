use gpui_kit::ElementId;

use super::scoped;

pub const SETTINGS_USAGE: &str = "settings-usage";
pub const SETTINGS_LED: &str = "settings-led";
pub const SETTINGS_USAGE_DAYS: &str = "settings-usage-days";
pub const SETTINGS_USAGE_TOLD: &str = "settings-usage-told";

pub fn usage_row(list: &'static str, key: String) -> ElementId {
    scoped(list, key)
}

pub fn usage_silent(agent: &str) -> ElementId {
    scoped("usage-silent", agent.to_owned())
}

pub const SETTINGS_HERE: &str = "settings-here";
pub const SETTINGS_COUNTS_OPENED: &str = "settings-counts-opened";
pub const SETTINGS_FORGET_OPENED: &str = "settings-forget-opened";
pub const SETTINGS_COPY_OPENED: &str = "settings-copy-opened";
pub const SETTINGS_OPENED: &str = "settings-opened";
pub const SETTINGS_ASKS_WEEKLY: &str = "settings-asks-weekly";
pub const SETTINGS_COPY_ANSWERS: &str = "settings-copy-answers";
pub const SETTINGS_ANSWERS: &str = "settings-answers";
pub const SETTINGS_FORGET_ANSWERS: &str = "settings-forget-answers";
pub const HOME_IN_THE_WAY: &str = "home-in-the-way";
pub const HOME_IN_THE_WAY_WORDS: &str = "home-in-the-way-words";
pub const HOME_IN_THE_WAY_SAVE: &str = "home-in-the-way-save";
pub const HOME_IN_THE_WAY_LATER: &str = "home-in-the-way-later";
pub const HOME_IN_THE_WAY_NEVER: &str = "home-in-the-way-never";

pub fn opened_in_week(week: String) -> ElementId {
    scoped("settings-opened-week", week)
}

pub fn answer_of(at: i64) -> ElementId {
    scoped("settings-answer", at.to_string())
}

pub fn forget_answer(at: i64) -> ElementId {
    scoped("settings-forget-answer", at.to_string())
}
