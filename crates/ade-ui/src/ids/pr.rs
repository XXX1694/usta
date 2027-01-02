use gpui_kit::ElementId;

use super::scoped;

pub const PR_SHEET: &str = "pr-sheet";
pub const PR_PAGE: &str = "pr-page";
pub const PR_HEADING: &str = "pr-heading";
pub const PR_FILES: &str = "pr-files";
pub const PR_OPENS_THERE: &str = "pr-opens-there";
pub const PR_NUMBERS: &str = "pr-numbers";
pub const PR_STAT: &str = "pr-stat";
pub const PR_BACK: &str = "pr-back";
pub const PR_LOG: &str = "pr-log";
pub const PR_STRIP: &str = "pr-strip";
pub const PR_RUN_AGAIN: &str = "pr-run-again";
pub const PR_LET_CLAUDE_FIX: &str = "pr-let-claude-fix";
pub const PR_PASSED: &str = "pr-passed";
pub const PR_MORE_COMMENTS: &str = "pr-more-comments";
pub const PR_MERGE_ASKS: &str = "pr-merge-asks";
pub const PR_MERGES: &str = "pr-merges";
pub const PR_STILL_OPEN: &str = "pr-still-open";
pub const PR_WITHOUT_MINE: &str = "pr-without-mine";
pub const PR_ADD_MINE: &str = "pr-add-mine";
pub const PR_MERGES_NOT: &str = "pr-merges-not";
pub const PR_WAY: &str = "pr-way";
pub const PR_FORM: &str = "pr-form";
pub const PR_FORM_CLOSE: &str = "pr-form-close";
pub const PR_TITLE: &str = "pr-title";
pub const PR_BODY: &str = "pr-body";
pub const PR_BASE: &str = "pr-base";
pub const PR_AS_A_DRAFT: &str = "pr-as-a-draft";
pub const ISSUE_NOTE: &str = "issue-note";
pub const ISSUE_NOTE_COPY: &str = "issue-note-copy";
pub const ISSUE_NOTE_CANCEL: &str = "issue-note-cancel";
pub const ISSUE_NOTE_SEND: &str = "issue-note-send";
pub const ISSUE_NOTE_TOLD: &str = "issue-note-told";
pub const PR_NEW_THERE: &str = "pr-new-there";

pub fn pr_check(group: &str, name: &str) -> ElementId {
    scoped("pr-check", format!("{group}/{name}"))
}

pub fn pr_comment(thread: &str) -> ElementId {
    scoped("pr-comment", thread.to_owned())
}

pub fn pr_give_comment(thread: &str) -> ElementId {
    scoped("pr-give-comment", thread.to_owned())
}

pub fn issue_to_pick(number: u64) -> ElementId {
    scoped("issue-to-pick", number.to_string())
}
