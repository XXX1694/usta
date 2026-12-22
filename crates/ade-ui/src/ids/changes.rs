use gpui_kit::ElementId;

use super::scoped;

pub const CHANGES_VIEW: &str = "changes-view";
pub const CHANGES_REVIEW: &str = "changes-review";
pub const CHANGES_BRANCH: &str = "changes-branch";
pub const CHANGES_NOTE: &str = "changes-note";
pub const CHANGES_UNDO: &str = "changes-undo";
pub const CHANGES_NOTE_CLOSE: &str = "changes-note-close";
pub const CHANGES_MESSAGE: &str = "changes-message";
pub const COMMENT_BOX: &str = "comment-box";
pub const COMMENT_INPUT: &str = "comment-input";
pub const COMMENT_SEND: &str = "comment-send";
pub const COMMENT_CANCEL: &str = "comment-cancel";

pub fn staged(path: &str) -> ElementId {
    scoped("staged", path.to_owned())
}

pub fn discard(path: &str) -> ElementId {
    scoped("discard", path.to_owned())
}

pub fn hunk_revert(path: &str, old_start: u32) -> ElementId {
    ElementId::from((
        scoped("hunk-revert", path.to_owned()),
        old_start.to_string(),
    ))
}

pub fn diff_line(path: &str, old_start: u32, at: usize) -> ElementId {
    ElementId::from((
        scoped("diff-line", path.to_owned()),
        format!("{old_start}:{at}"),
    ))
}
