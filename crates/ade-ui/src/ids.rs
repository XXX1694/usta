use ade_core::{EventId, ProjectId, SessionId};
use gpui_kit::ElementId;

use crate::cockpit::GroupKey;

pub const SIDEBAR_HOME: &str = "sidebar-home";
pub const SIDEBAR_NEW_SESSION: &str = "sidebar-new-session";
pub const SIDEBAR_GROUPS: &str = "sidebar-groups";
pub const SIDEBAR_SEARCH: &str = "sidebar-search";
pub const SHELL_COLUMNS: &str = "shell-columns";
pub const HOME_SHOW_ALL: &str = "home-show-all";
pub const TITLE_WAITING: &str = "title-waiting";
pub const TITLE_MISSED: &str = "title-missed";
pub const HOME_PENDING: &str = "home-pending";
pub const HOME_SCROLL: &str = "home-scroll";
pub const SESSION_PIN: &str = "session-pin";
pub const SESSION_PANEL_TOGGLE: &str = "session-panel-toggle";
pub const TASKS_TOGGLE: &str = "tasks-toggle";
pub const TASKS_LIST: &str = "tasks-list";
pub const COMPOSER: &str = "composer";
pub const COMPOSER_MODE: &str = "composer-mode";
pub const COMPOSER_ATTACH: &str = "composer-attach";
pub const COMPOSER_SEND: &str = "composer-send";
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
pub const HOME_NEW_SESSION: &str = "home-new-session";
pub const HOME_START: &str = "home-start";
pub const SESSION_OPEN_TERMINAL: &str = "session-open-terminal";
pub const SESSION_BLANK: &str = "session-blank";
pub const SESSION_RESUME: &str = "session-resume";
pub const SESSION_SILENT: &str = "session-silent";
pub const SESSION_SILENT_TERMINAL: &str = "session-silent-terminal";
pub const SESSION_INSTALL_HOOKS: &str = "session-install-hooks";
pub const NEW_SESSION_FORM: &str = "new-session-form";
pub const NEW_SESSION_PROJECT: &str = "new-session-project";
pub const NEW_SESSION_AGENT: &str = "new-session-agent";
pub const NEW_SESSION_MODE: &str = "new-session-mode";
pub const NEW_SESSION_START: &str = "new-session-start";
pub const NEW_SESSION_CANCEL: &str = "new-session-cancel";

pub fn sidebar_session(id: SessionId) -> ElementId {
    scoped("sidebar-session", id.to_string())
}

pub fn sidebar_group(key: GroupKey) -> ElementId {
    let name = match key {
        GroupKey::Pinned => "pinned".to_owned(),
        GroupKey::Working => "working".to_owned(),
        GroupKey::Other => "other".to_owned(),
        GroupKey::Project(id) => id.to_string(),
    };
    scoped("sidebar-group", name)
}

pub fn pulse(place: &'static str, id: SessionId) -> ElementId {
    ElementId::from((scoped("pulse", id.to_string()), place))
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

pub fn timeline_event(id: EventId) -> ElementId {
    scoped("timeline-event", id.to_string())
}

pub fn permission_card(id: EventId) -> ElementId {
    scoped("permission-card", id.to_string())
}

pub fn permission_action(id: EventId, action: &'static str) -> ElementId {
    ElementId::from((scoped("permission", id.to_string()), action))
}

pub fn question_card(id: EventId) -> ElementId {
    scoped("question-card", id.to_string())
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

fn scoped(scope: &'static str, key: String) -> ElementId {
    ElementId::from((ElementId::from(scope), key))
}
