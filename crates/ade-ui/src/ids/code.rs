use std::path::Path;

use gpui_kit::ElementId;

use super::scoped;

pub const CODE_PAGE: &str = "code-page";
pub const CODE_TABS: &str = "code-tabs";
pub const CODE_MORE_TABS: &str = "code-more-tabs";
pub const CODE_TO_CHAT: &str = "code-to-chat";
pub const CODE_PATH: &str = "code-path";
pub const CODE_REASON: &str = "code-reason";
pub const CODE_PLACE_BEFORE: &str = "code-place-before";
pub const CODE_PLACE_AFTER: &str = "code-place-after";
pub const CODE_NOTHING: &str = "code-nothing";
pub const CODE_OPEN_FILE: &str = "code-open-file";

pub fn code_tab(path: &Path) -> ElementId {
    scoped("code-tab", path.display().to_string())
}

pub fn code_close(path: &Path) -> ElementId {
    scoped("code-close", path.display().to_string())
}

pub fn code_changed(path: &str) -> ElementId {
    scoped("code-changed", path.to_owned())
}

pub fn code_site(place: &str, part: &str) -> ElementId {
    scoped("code-site", format!("{place}/{part}"))
}

pub fn code_act(place: usize) -> ElementId {
    scoped("code-act", place.to_string())
}
