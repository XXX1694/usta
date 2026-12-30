use gpui_kit::ElementId;

use super::scoped;

pub const PREVIEW_RUN: &str = "preview-run";
pub const PREVIEW_PORT: &str = "preview-port";
pub const PREVIEW_PLACE: &str = "preview-place";
pub const PREVIEW_SETTINGS: &str = "preview-settings";
pub const PREVIEW_OPEN: &str = "preview-open";
pub const PREVIEW_SETUP: &str = "preview-setup";
pub const PREVIEW_FRAME: &str = "preview-frame";
pub const PREVIEW_PICTURE: &str = "preview-picture";
pub const PREVIEW_TOUCH_LOST: &str = "preview-touch-lost";
pub const PREVIEW_POINT: &str = "preview-point";
pub const POINTED_LABEL: &str = "pointed-label";
pub const POINTED_NAME: &str = "pointed-name";
pub fn pointing(key: &str) -> ElementId {
    scoped("pointing", key.to_owned())
}
pub fn preview_screen(index: usize) -> ElementId {
    if index == 0 {
        ElementId::from(PREVIEW_PICTURE)
    } else {
        scoped("preview-picture", index.to_string())
    }
}
pub fn live_screen(key: &str) -> ElementId {
    scoped("live-screen", key.to_owned())
}
pub fn live_state(key: &str) -> ElementId {
    scoped("live-state", key.to_owned())
}
pub fn live_unpainted(key: &str) -> ElementId {
    scoped("live-unpainted", key.to_owned())
}
pub fn live_holder(key: &str) -> ElementId {
    scoped("live-holder", key.to_owned())
}
pub fn live_source(key: &str) -> ElementId {
    scoped("live-source", key.to_owned())
}
pub fn live_restart(key: &str) -> ElementId {
    scoped("live-restart", key.to_owned())
}
pub fn live_button(key: &str, button: &str) -> ElementId {
    scoped("live-button", format!("{key}-{button}"))
}
pub const PREVIEW_DEVICE: &str = "preview-device";
pub const PREVIEW_DEVICE_NOTE: &str = "preview-device-note";
pub const PREVIEW_BY_CABLE: &str = "preview-by-cable";
pub const PREVIEW_RELOAD: &str = "preview-reload";
pub const PREVIEW_RESTART: &str = "preview-restart";
pub fn phone_row(phone: &str) -> ElementId {
    scoped("phone-row", phone.to_owned())
}
pub fn phone_choice(phone: &str) -> ElementId {
    scoped("phone-choice", phone.to_owned())
}
pub const PREVIEW_MISSING: &str = "preview-missing";
