use gpui_kit::ElementId;

use super::scoped;

pub const SESSION_MCP: &str = "session-mcp";
pub const CONNECTIONS_HEAD: &str = "connections-head";
pub const CONNECTIONS_PROJECT: &str = "connections-project";
pub const CONNECTIONS_CHECK: &str = "connections-check";
pub const CONNECTIONS_WARNINGS: &str = "connections-warnings";
pub const TASK_LINK: &str = "task-link";
pub const TASK_LINK_WAY: &str = "task-link-way";
pub const SENTRY_ORGANIZATION: &str = "sentry-organization";
pub const SENTRY_PROJECT: &str = "sentry-project";
pub const CONNECTING_CHECK: &str = "connections-errand-check";
pub const CONNECTING_CLOSE: &str = "connections-errand-close";
pub const CONNECTING_STATE: &str = "connections-errand-state";

pub fn connection(name: &str) -> ElementId {
    scoped("connection", name.to_owned())
}

pub fn connection_way(name: &str) -> ElementId {
    scoped("connection-way", name.to_owned())
}

pub fn connection_aside(name: &str) -> ElementId {
    scoped("connection-aside", name.to_owned())
}
