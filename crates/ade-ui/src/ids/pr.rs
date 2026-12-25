use gpui_kit::ElementId;

use super::scoped;

pub const PR_SHEET: &str = "pr-sheet";
pub const PR_PAGE: &str = "pr-page";
pub const PR_FILES: &str = "pr-files";
pub const PR_STAT: &str = "pr-stat";
pub const PR_BACK: &str = "pr-back";
pub const PR_LOG: &str = "pr-log";
pub const PR_PASSED: &str = "pr-passed";
pub const PR_MORE_COMMENTS: &str = "pr-more-comments";

pub fn pr_check(group: &str, name: &str) -> ElementId {
    scoped("pr-check", format!("{group}/{name}"))
}

pub fn pr_comment(thread: &str) -> ElementId {
    scoped("pr-comment", thread.to_owned())
}

pub fn pr_give_comment(thread: &str) -> ElementId {
    scoped("pr-give-comment", thread.to_owned())
}
