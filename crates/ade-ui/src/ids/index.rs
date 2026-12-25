use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const CHANGES_INDEX: &str = "changes-index";

pub fn index_file(path: &str) -> ElementId {
    scoped("changes-index-file", path.to_owned())
}

pub fn index_file_name(path: &str) -> ElementId {
    scoped("changes-index-name", path.to_owned())
}

pub fn index_figures(session: SessionId, path: &str) -> ElementId {
    ElementId::from((
        scoped("changes-index-figures", session.to_string()),
        path.to_owned(),
    ))
}
