use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const DIFF_KEYS: &str = "diff-keys";
pub const CHANGES_PINNED: &str = "changes-pinned";
pub const CHANGES_REVIEW: &str = "changes-review";
pub const CHANGES_ROAD: &str = "changes-road";
pub const CHANGES_PAGE: &str = "changes-page";
pub const CHANGES_MADE: &str = "changes-made";
pub const CHANGES_OPENING: &str = "changes-opening";
pub const CHANGES_NOTE: &str = "changes-note";
pub const CHANGES_NOTE_TEXT: &str = "changes-note-text";
pub const CHANGES_SET_UP_GIT: &str = "changes-set-up-git";
pub const CHANGES_UNDO: &str = "changes-undo";
pub const CHANGES_NOTE_CLOSE: &str = "changes-note-close";
pub const CHANGES_NOT_FOLLOWED: &str = "changes-not-followed";
pub const CHANGES_READ_ANEW: &str = "changes-read-anew";
pub const CHANGES_MESSAGE: &str = "changes-message";
pub const CHANGES_UNSAVED: &str = "changes-unsaved";
pub const CHANGES_SAVE: &str = "changes-save";
pub const CHANGES_TAKING: &str = "changes-taking";
pub const CHANGES_TAKE: &str = "changes-take";
pub const CHANGES_STOPPING: &str = "changes-stopping";
pub const CHANGES_SERVER_WORKS: &str = "changes-server-works";
pub const CHANGES_STOP: &str = "changes-stop";
pub const CHANGES_ADD_THE_REQUEST: &str = "changes-add-the-request";

pub fn changed_rest(path: &str) -> ElementId {
    scoped("changed-rest", path.to_owned())
}

pub fn changed_picture(path: &str) -> ElementId {
    scoped("changed-picture", path.to_owned())
}

pub const COMMENT_BOX: &str = "comment-box";
pub const COMMENT_INPUT: &str = "comment-input";
pub const COMMENT_SEND: &str = "comment-send";
pub const COMMENT_CANCEL: &str = "comment-cancel";
pub const LINE_CHANGE: &str = "line-change";
pub const LINE_FIELD: &str = "line-field";
pub const LINE_SAVE: &str = "line-save";

pub fn pinned(id: ElementId) -> ElementId {
    ElementId::from((id, "pinned"))
}

pub fn changed_file_name(path: &str) -> ElementId {
    scoped("changed-file-name", path.to_owned())
}

pub fn changed_file_figures(session: SessionId, path: &str) -> ElementId {
    ElementId::from((
        scoped("changed-file-figures", session.to_string()),
        path.to_owned(),
    ))
}

pub fn changed_figures(session: SessionId) -> ElementId {
    scoped("changed-figures", session.to_string())
}

pub fn commit_made(id: &str) -> ElementId {
    scoped("commit-made", id.to_owned())
}

pub fn leaving_file(path: &str) -> ElementId {
    scoped("leaving-file", path.to_owned())
}

pub fn changed_file_menu(path: &str) -> ElementId {
    scoped("changed-file-menu", path.to_owned())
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
