use gpui_kit::ElementId;

use super::scoped;

pub const KEYS_LIST: &str = "keys-list";
pub const KEYS_SEARCH: &str = "keys-search";
pub const KEYS_TOLD: &str = "keys-told";
pub const KEYS_MOVE: &str = "keys-move";
pub const KEYS_CANCEL: &str = "keys-cancel";
pub const KEYS_RESTORE: &str = "keys-restore";
pub const KEYS_UNREAD: &str = "keys-unread";

pub const SETTINGS_HINTS: &str = "settings-hints";

pub fn tip(name: &str) -> ElementId {
    scoped("tip", name.to_owned())
}

pub fn tip_close(name: &str) -> ElementId {
    scoped("tip-close", name.to_owned())
}

pub fn keys_row(command: &str) -> ElementId {
    scoped("keys-row", command.to_owned())
}

pub fn keys_of(command: &str) -> ElementId {
    scoped("keys-of", command.to_owned())
}

pub fn usual_keys_of(command: &str) -> ElementId {
    scoped("usual-keys-of", command.to_owned())
}

pub fn keys_lost(command: &str, turn: usize) -> ElementId {
    scoped("keys-lost", format!("{command}-{turn}"))
}
