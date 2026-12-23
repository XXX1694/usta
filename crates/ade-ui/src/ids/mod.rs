use ade_core::{EventId, ProjectId, SessionId};
use gpui_kit::{ElementId, SharedString};

use crate::cockpit::{GroupKey, HomeKey};

mod board;
mod changes;
mod commits;
mod composer;
mod drawing;
mod fault;
mod forms;
mod look;
mod manage;
mod permission;
mod preview;
mod readiness;
mod subagent;
mod team;
mod worktrees;

pub use board::*;
pub use changes::*;
pub use commits::*;
pub use composer::*;
pub use drawing::*;
pub use fault::*;
pub use forms::*;
pub use look::*;
pub use manage::*;
pub use permission::*;
pub use preview::*;
pub use readiness::*;
pub use subagent::*;
pub use team::*;
pub use worktrees::*;

pub const REFUSAL_QUIT: &str = "refusal-quit";
pub const REFUSAL_MARK: &str = "refusal-mark";
pub const SIDEBAR_EDGE: &str = "sidebar-edge";
pub const SIDEBAR_HOME: &str = "sidebar-home";
pub const SIDEBAR_NEW_SESSION: &str = "sidebar-new-session";
pub const SIDEBAR_GROUPS: &str = "sidebar-groups";
pub const SIDEBAR_SEARCH: &str = "sidebar-search";
pub const SHELL_COLUMNS: &str = "shell-columns";
pub const HOME_SHOW_ALL: &str = "home-show-all";
pub const TITLE_WAITING: &str = "title-waiting";
pub const TITLE_MISSED: &str = "title-missed";
pub const HOME_PENDING: &str = "home-pending";
pub const HOME_KEYS: &str = "home-keys";
pub const HOME_SCROLL: &str = "home-scroll";
pub const HOME_PROJECTS: &str = "home-projects";
pub const SESSION_PIN: &str = "session-pin";
pub const FEED_KEYS: &str = "feed-keys";
pub const SESSION_TIMELINE: &str = "session-timeline";
pub const SESSION_PANEL_TOGGLE: &str = "session-panel-toggle";
pub const SIDEBAR_TOGGLE: &str = "sidebar-toggle";
pub const TASKS_TOGGLE: &str = "tasks-toggle";
pub const TASKS_LIST: &str = "tasks-list";
pub const EFFORT_POPOVER: &str = "effort-popover";
pub const EFFORT_SLIDER: &str = "effort-slider";
pub const EFFORT_PANEL: &str = "effort-panel";
pub const SLASH_LIST: &str = "slash-list";
pub const GOAL_CARD: &str = "goal-card";
pub const GOAL_SIGN: &str = "goal-sign";
pub const GOAL_STOP: &str = "goal-stop";
pub const GOAL_STATUS: &str = "goal-status";
pub const USAGE_COMPACT: &str = "usage-compact";
pub const USAGE_CONTEXT: &str = "usage-context";
pub const USAGE_LINE: &str = "usage-line";
pub const PANEL_TABS: &str = "panel-tabs";
pub const PANEL_BODY: &str = "panel-body";
pub const CHANGES_SCROLL: &str = "changes-scroll";
pub const CHANGES_COMMIT: &str = "changes-commit";
pub const CHANGES_OPEN_PR: &str = "changes-open-pr";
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
pub const SESSION_BLANK: &str = "session-blank";
pub const SESSION_THINKING: &str = "session-thinking";
pub const FIELD: &str = "field";
pub const FIELD_TRAIL: &str = "field-trail";
pub const SESSION_RESUME: &str = "session-resume";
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
    let name = match key {
        GroupKey::Pinned => "pinned".to_owned(),
        GroupKey::Active => "active".to_owned(),
        GroupKey::Other => "other".to_owned(),
        GroupKey::Project(id) => id.to_string(),
    };
    scoped("sidebar-group", name)
}

pub fn pulse(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("pulse", id.to_string()), place))
}

pub fn home_section(key: HomeKey) -> ElementId {
    let name = match key {
        HomeKey::NeedsYou => "needs-you",
        HomeKey::Working => "working",
        HomeKey::Review => "review",
        HomeKey::Idle => "idle",
    };
    scoped("home-section", name.to_owned())
}

pub fn home_card(id: SessionId) -> ElementId {
    scoped("home-card", id.to_string())
}

pub fn home_steps(id: SessionId) -> ElementId {
    scoped("home-steps", id.to_string())
}

pub fn home_steps_list(id: SessionId) -> ElementId {
    scoped("home-steps-list", id.to_string())
}

pub fn task_meter(id: SessionId) -> ElementId {
    scoped("task-meter", id.to_string())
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

pub fn question_mark(id: EventId) -> ElementId {
    scoped("question-mark", id.to_string())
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
pub const SESSION_CHECKS: &str = "session-checks";
pub const QA_RESULT: &str = "qa-result";
pub const PICTURE: &str = "picture";
pub const RUNTIME_REQUESTS: &str = "runtime-requests";
pub const RUNTIME_CHECKS: &str = "runtime-checks";
pub const PROJECT_TABS: &str = "project-tabs";
pub const PROJECT_RUN: &str = "project-run";
pub const PROJECT_NEW_SESSION: &str = "project-new-session";
pub const PROJECT_SCROLL: &str = "project-scroll";
pub const PROJECT_OWN_LINE: &str = "project-own-line";
pub const PROJECT_PROBLEM: &str = "project-problem";
pub const RUN_SETUP: &str = "run-setup";
pub const RUN_DEV: &str = "run-dev";
pub const RUN_PREVIEW: &str = "run-preview";
pub const RUN_WAITING: &str = "run-waiting";
pub const RUN_APPROVE: &str = "run-approve";
pub const RUN_SAVE: &str = "run-save";
pub const CHECKS_STANDING: &str = "checks-standing";
pub const CHECKS_STILL_RUNNING: &str = "checks-still-running";
pub const CHECKS_APPROVE: &str = "checks-approve";
pub const CHECKS_REVOKE: &str = "checks-revoke";
pub const CHECKS_USE_SUGGESTED: &str = "checks-use-suggested";
pub const CHECKS_RETRIES: &str = "checks-retries";
pub const CHECKS_TIME_LIMIT: &str = "checks-time-limit";
pub const CHECK_NAME: &str = "check-name";
pub const CHECK_COMMAND: &str = "check-command";
pub const CHECK_ADD: &str = "check-add";
pub const CHECK_FORM: &str = "check-form";
pub const KIT_ADD: &str = "kit-add";
pub const KIT_NEW: &str = "kit-new";
pub const KIT_IMPORT: &str = "kit-import";
pub const KIT_EMPTY: &str = "kit-empty";
pub const KIT_NAME: &str = "kit-name";
pub const KIT_DESCRIPTION: &str = "kit-description";
pub const KIT_BODY: &str = "kit-body";
pub const KIT_MODEL: &str = "kit-model";
pub const KIT_KEEP: &str = "kit-keep";
pub const KIT_SAVE: &str = "kit-save";
pub const KIT_CANCEL: &str = "kit-cancel";
pub const KIT_NOTE: &str = "kit-note";
pub const IMPORT_SAVE: &str = "import-save";
pub const IMPORT_CANCEL: &str = "import-cancel";

pub fn timeline_event(id: EventId) -> ElementId {
    scoped("timeline-event", id.to_string())
}

pub fn prompt(id: EventId) -> ElementId {
    scoped("prompt", id.to_string())
}

pub fn prompt_more(id: EventId) -> ElementId {
    scoped("prompt-more", id.to_string())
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

pub fn suggestion_use(field: &'static str) -> ElementId {
    scoped("suggestion-use", field.to_owned())
}

pub fn check_listed(scope: &'static str, name: &str) -> ElementId {
    scoped(scope, format!("check {name}"))
}

pub fn check_row(name: &str) -> ElementId {
    scoped("check-row", name.to_owned())
}

pub fn check_remove(name: &str) -> ElementId {
    scoped("check-remove", name.to_owned())
}

pub fn kit_row(kind: &'static str, name: &str) -> ElementId {
    ElementId::from((scoped("kit-row", name.to_owned()), kind))
}

pub fn kit_edit(kind: &'static str, name: &str) -> ElementId {
    ElementId::from((scoped("kit-edit", name.to_owned()), kind))
}

pub fn kit_remove(kind: &'static str, name: &str) -> ElementId {
    ElementId::from((scoped("kit-remove", name.to_owned()), kind))
}

pub fn import_row(source: &str) -> ElementId {
    scoped("import-row", source.to_owned())
}

pub fn import_include(source: &str) -> ElementId {
    scoped("import-include", source.to_owned())
}

pub fn import_name(source: &str) -> ElementId {
    scoped("import-name", source.to_owned())
}

pub fn import_description(source: &str) -> ElementId {
    scoped("import-description", source.to_owned())
}

fn scoped(scope: &'static str, key: String) -> ElementId {
    ElementId::from((ElementId::from(scope), key))
}

pub fn check_command(name: &str) -> ElementId {
    scoped("check-command", name.to_owned())
}

pub fn run_command(label: &str) -> ElementId {
    scoped("run-command", label.to_owned())
}

pub fn decided(card: EventId) -> ElementId {
    scoped("decided", card.to_string())
}
