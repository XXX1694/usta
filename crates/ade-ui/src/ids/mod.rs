use ade_core::{EventId, ProjectId, SessionId};
use gpui_kit::{ElementId, SharedString};

use crate::cockpit::GroupKey;

mod back;
mod bar;
mod before;
mod board;
mod broke;
mod called;
mod changes;
mod chapters;
mod code;
mod collide;
mod commits;
mod composer;
mod connections;
mod decisions;
mod drawing;
mod fault;
mod forms;
mod index;
mod keys;
mod knowledge;
mod line;
mod look;
mod manage;
mod permission;
mod phone;
mod pr;
mod preview;
mod project;
mod proof;
mod queue;
mod readiness;
mod rule;
mod saved;
mod services;
mod shelf;
mod side_talk;
mod strip;
mod subagent;
mod team;
mod triage;
mod usage;
mod variants;
mod why;
mod win;
mod worktrees;

pub use back::*;
pub use bar::*;
pub use before::*;
pub use board::*;
pub use broke::*;
pub use called::*;
pub use changes::*;
pub use chapters::*;
pub use code::*;
pub use collide::*;
pub use commits::*;
pub use composer::*;
pub use connections::*;
pub use decisions::*;
pub use drawing::*;
pub use fault::*;
pub use forms::*;
pub use index::*;
pub use keys::*;
pub use knowledge::*;
pub use line::*;
pub use look::*;
pub use manage::*;
pub use permission::*;
pub use phone::*;
pub use pr::*;
pub use preview::*;
pub use project::*;
pub use proof::*;
pub use queue::*;
pub use readiness::*;
pub use rule::*;
pub use saved::*;
pub use services::*;
pub use shelf::*;
pub use side_talk::*;
pub use strip::*;
pub use subagent::*;
pub use team::*;
pub use triage::*;
pub use usage::*;
pub use variants::*;
pub use why::*;
pub use win::*;
pub use worktrees::*;

pub const SIDEBAR_EDGE: &str = "sidebar-edge";
pub const SIDEBAR_GROUPS: &str = "sidebar-groups";
pub const SIDEBAR_LIST: &str = "sidebar-list";
pub const SIDEBAR_PLATE: &str = "sidebar-plate";
pub const PALETTE_NOTHING: &str = "palette-nothing";
pub const PALETTE_NOTE: &str = "palette-note";
pub const SHELL_COLUMNS: &str = "shell-columns";
pub const TITLE_WAITING: &str = "title-waiting";
pub const TITLE_MISSED: &str = "title-missed";
pub const HOME_KEYS: &str = "home-keys";
pub const HOME_SCROLL: &str = "home-scroll";
pub const HOME_PROJECTS: &str = "home-projects";
pub const SESSION_PIN: &str = "session-pin";
pub const SESSION_TOLD: &str = "session-told";
pub const FEED_KEYS: &str = "feed-keys";
pub const SESSION_TIMELINE: &str = "session-timeline";
pub const SESSION_PANEL_TOGGLE: &str = "session-panel-toggle";
pub const TASKS_TOGGLE: &str = "tasks-toggle";
pub const TASKS_LIST: &str = "tasks-list";
pub const EFFORT_PANEL: &str = "effort-panel";
pub const SLASH_LIST: &str = "slash-list";
pub const GOAL_CARD: &str = "goal-card";
pub const GOAL_SIGN: &str = "goal-sign";
pub const GOAL_BACK: &str = "goal-back";
pub const GOAL_STOP: &str = "goal-stop";
pub const GOAL_STATUS: &str = "goal-status";
pub const PANEL_TABS: &str = "panel-tabs";
pub const PANEL_BODY: &str = "panel-body";
pub const CHANGES_SCROLL: &str = "changes-scroll";
pub const CHANGES_COMMIT: &str = "changes-commit";
pub const ISSUE_NOTE: &str = "issue-note";
pub const ISSUE_NOTE_COPY: &str = "issue-note-copy";
pub const ISSUE_NOTE_CANCEL: &str = "issue-note-cancel";
pub const ISSUE_NOTE_SEND: &str = "issue-note-send";
pub const ISSUE_NOTE_TOLD: &str = "issue-note-told";
pub const CHANGES_OPEN_PR: &str = "changes-open-pr";
pub const CHANGES_SET_ASIDE: &str = "changes-set-aside";
pub const CHANGES_TAKE_ALONG: &str = "changes-take-along";
pub const CHANGES_ENTER: &str = "changes-enter";
pub const CHANGES_GET: &str = "changes-get";
pub const CHANGES_PR: &str = "changes-pr";
pub const CHANGES_PR_OVER: &str = "changes-pr-over";
pub const CHANGES_PR_UNDER: &str = "changes-pr-under";
pub const CHANGES_MORE: &str = "changes-more";
pub const CHANGES_FINISH_MERGE: &str = "changes-finish-merge";
pub const CHANGES_CONFLICTS: &str = "changes-conflicts";
pub const CHANGES_BEGIN_BRANCH: &str = "changes-begin-branch";
pub const CHANGES_MERGE_SLOT: &str = "changes-merge-slot";
pub const PREVIEW_SURFACES: &str = "preview-surfaces";
pub const QA_CARD: &str = "qa-card";
pub const TERMINAL_TABS: &str = "terminal-tabs";
pub const TERMINAL_NEW: &str = "terminal-new";
pub const TERMINAL_MAXIMIZE: &str = "terminal-maximize";
pub const TERMINAL_OPEN_SHELL: &str = "terminal-open-shell";
pub const TERMINAL_RESTART: &str = "terminal-restart";
pub const TERMINAL_ENDED: &str = "terminal-ended";
pub const SIDEBAR_ADD_PROJECT: &str = "sidebar-add-project";
pub const SIDEBAR_SETTINGS: &str = "sidebar-settings";
pub const PALETTE: &str = "palette";
pub const GALLERY_SCROLL: &str = "gallery-scroll";
pub const HOME_NEW_SESSION: &str = "home-new-session";
pub const HOME_START: &str = "home-start";
pub const SESSION_OPEN_TERMINAL: &str = "session-open-terminal";
pub const PAGE_RUNNING_HEAD: &str = "page-running-head";
pub const SESSION_BLANK: &str = "session-blank";
pub const SESSION_FIRST: &str = "session-first";
pub const SESSION_FIRST_WAITS: &str = "session-first-waits";
pub const SESSION_QUESTION: &str = "session-question";
pub const SESSION_MAY_RUN_UNASKED: &str = "session-may-run-unasked";
pub const SESSION_DONE: &str = "session-done";
pub const SESSION_THINKING: &str = "session-thinking";
pub const FIELD: &str = "field";
pub const FIELD_TRAIL: &str = "field-trail";
pub const SESSION_RESUME: &str = "session-resume";
pub const SESSION_TAKING: &str = "session-taking";
pub const SESSION_TAKE: &str = "session-take";
pub const SESSION_ENDED: &str = "session-ended";
pub const SESSION_STARTING: &str = "session-starting";
pub const SESSION_NOTICE: &str = "session-notice";
pub const SESSION_NOTICE_COMMAND: &str = "session-notice-command";
pub const SESSION_NOTICE_SIGN: &str = "session-notice-sign";
pub const SESSION_NOTICE_MAIN: &str = "session-notice-main";
pub const SESSION_NOTICE_ALSO: &str = "session-notice-also";
pub const SESSION_NOTICE_DETAILS: &str = "session-notice-details";
pub const SESSION_NOTICE_COPY: &str = "session-notice-copy";
pub const SESSION_NOTICE_RAW: &str = "session-notice-raw";
pub const SESSION_ALONG_MAIN: &str = "session-along-main";
pub const SESSION_ALONG_ALSO: &str = "session-along-also";
pub const SESSION_WENT_BACK: &str = "session-went-back";
pub const SESSION_BACK_UNDO: &str = "session-back-undo";
pub const SESSION_BACK_AGAIN: &str = "session-back-again";
pub const SESSION_INSTALL_HOOKS: &str = "session-install-hooks";

pub fn gallery_section(title: &str) -> ElementId {
    ElementId::Name(SharedString::from(format!(
        "gallery-section-{}",
        title.to_lowercase().replace(' ', "-")
    )))
}

pub fn gallery_contents(title: &str) -> ElementId {
    ElementId::Name(SharedString::from(format!(
        "gallery-contents-{}",
        title.to_lowercase().replace(' ', "-")
    )))
}

pub fn sidebar_session(id: SessionId) -> ElementId {
    scoped("sidebar-session", id.to_string())
}

pub fn sidebar_group(key: GroupKey) -> ElementId {
    scoped("sidebar-group", key.name())
}

pub fn pulse(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("pulse", id.to_string()), place))
}

pub fn home_section(name: &'static str) -> ElementId {
    scoped("home-section", name.to_owned())
}

pub fn home_more(name: &'static str) -> ElementId {
    scoped("home-more", name.to_owned())
}

pub fn home_more_line(name: &'static str) -> ElementId {
    scoped("home-more-line", name.to_owned())
}

pub fn home_card(id: SessionId) -> ElementId {
    scoped("home-card", id.to_string())
}

pub fn home_review(id: SessionId) -> ElementId {
    scoped("home-review", id.to_string())
}

pub fn session_note(id: SessionId) -> ElementId {
    scoped("session-note", id.to_string())
}

pub fn home_resume(id: SessionId) -> ElementId {
    scoped("home-resume", id.to_string())
}

pub fn home_project(id: ProjectId) -> ElementId {
    scoped("home-project", id.to_string())
}

pub fn timeline_row(id: EventId) -> ElementId {
    scoped("timeline-row", id.to_string())
}

pub fn timeline_detail(id: EventId) -> ElementId {
    scoped("timeline-detail", id.to_string())
}

pub fn told_place(id: EventId, line: usize) -> ElementId {
    scoped("told-place", format!("{id}-{line}"))
}

pub fn emblem(id: EventId) -> ElementId {
    scoped("emblem", id.to_string())
}

pub fn speaker(id: EventId) -> ElementId {
    scoped("speaker", id.to_string())
}

pub fn entered(id: EventId) -> ElementId {
    scoped("entered", id.to_string())
}

pub fn thinking(id: SessionId) -> ElementId {
    scoped("thinking", id.to_string())
}

pub const TOASTS: &str = "toasts";

pub fn toast(id: u64) -> ElementId {
    scoped("toast", id.to_string())
}

pub fn toast_place(place: u64) -> ElementId {
    scoped("toast-place", place.to_string())
}

pub fn toast_entered(id: u64) -> ElementId {
    scoped("toast-entered", id.to_string())
}

pub fn toast_close(id: u64) -> ElementId {
    scoped("toast-close", id.to_string())
}

pub fn slash_row(text: &str) -> ElementId {
    scoped("slash-row", text.to_owned())
}

pub fn effort_level(id: SessionId) -> ElementId {
    scoped("effort-level", id.to_string())
}

pub fn qa_capture(id: EventId) -> ElementId {
    scoped("qa-capture", id.to_string())
}
pub const SESSION_RUN: &str = "session-run";
pub const QA_RESULT: &str = "qa-result";
pub const QA_MORE: &str = "qa-more";

pub fn qa_step(id: EventId) -> ElementId {
    scoped("qa-step", id.to_string())
}
pub const PICTURE: &str = "picture";
pub const RUNTIME_REQUESTS: &str = "runtime-requests";
pub const RUNTIME_CHECKS: &str = "runtime-checks";

pub fn timeline_event(id: EventId) -> ElementId {
    scoped("timeline-event", id.to_string())
}

pub fn prompt(id: EventId) -> ElementId {
    scoped("prompt", id.to_string())
}

pub fn prompt_more(id: EventId) -> ElementId {
    scoped("prompt-more", id.to_string())
}

pub fn prompt_change(id: EventId) -> ElementId {
    scoped("prompt-change", id.to_string())
}

pub fn prompt_stops(id: EventId) -> ElementId {
    scoped("prompt-stops", id.to_string())
}

pub fn prompt_words(id: EventId) -> ElementId {
    scoped("prompt-words", id.to_string())
}

pub fn prompt_line(id: EventId, at: usize) -> ElementId {
    scoped("prompt-line", format!("{id}-{at}"))
}

pub fn prompt_page(id: EventId) -> ElementId {
    scoped("prompt-page", id.to_string())
}

pub fn agent_text(id: EventId) -> ElementId {
    scoped("agent-text", id.to_string())
}

pub fn question_card(id: EventId) -> ElementId {
    scoped("question-card", id.to_string())
}

pub fn question_options(id: EventId) -> ElementId {
    scoped("question-options", id.to_string())
}

pub fn question_option(id: EventId, index: usize) -> ElementId {
    ElementId::from((scoped("question-option", id.to_string()), index.to_string()))
}

pub fn question_action(id: EventId, action: &'static str) -> ElementId {
    ElementId::from((scoped("question", id.to_string()), action))
}

pub fn changed_file(path: &str) -> ElementId {
    scoped("changed-file", path.to_owned())
}

pub fn viewed(path: &str) -> ElementId {
    scoped("viewed", path.to_owned())
}

pub fn terminal_tab(tab: u64) -> ElementId {
    ElementId::from(("terminal-tab", tab))
}

pub fn terminal_close(tab: u64) -> ElementId {
    ElementId::from(("terminal-close", tab))
}

pub fn project_menu(id: ProjectId) -> ElementId {
    scoped("project-menu", id.to_string())
}

pub fn sidebar_checks(id: SessionId) -> ElementId {
    scoped("sidebar-checks", id.to_string())
}

pub fn sidebar_waiting(id: SessionId) -> ElementId {
    scoped("sidebar-waiting", id.to_string())
}

fn scoped(scope: &'static str, key: String) -> ElementId {
    ElementId::from((ElementId::from(scope), key))
}

pub fn palette_sign(letter: &str) -> ElementId {
    scoped("palette-sign", letter.to_owned())
}

pub fn decided(card: EventId) -> ElementId {
    scoped("decided", card.to_string())
}
