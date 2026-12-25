use gpui_kit::ElementId;

use super::scoped;

pub const SERVICES: &str = "services";
pub const SERVICES_LIST: &str = "services-list";
pub const SERVICES_SCROLL: &str = "services-scroll";
pub const SERVICES_SHARED: &str = "services-shared";
pub const SERVICES_OTHERS: &str = "services-others";
pub const SERVICES_UNREAD: &str = "services-unread";
pub const OPEN_DOCKER: &str = "open-docker";
pub const SERVICE_LOG: &str = "service-log";
pub const SERVICE_LOG_CHOICE: &str = "service-log-choice";
pub const SERVICE_LOG_FOOT: &str = "service-log-foot";
pub const SERVICE_LOG_GIVE: &str = "service-log-give";
pub const SERVICE_LOG_LATEST: &str = "service-log-latest";
pub const SERVICE_LOG_SKIPPED: &str = "service-log-skipped";
pub fn service_log_line(number: u64) -> ElementId {
    scoped("service-log-line", number.to_string())
}
pub const SERVICES_ALL: &str = "services-all";
pub const SERVICES_ALLOW: &str = "services-allow";
pub const SERVICES_OPEN_FILE: &str = "services-open-file";
pub const SERVICES_QUESTION: &str = "services-question";
pub const SERVICES_TERMINAL: &str = "services-terminal";
pub const SERVICE_TROUBLE: &str = "service-trouble";
pub fn service_start(name: &str) -> ElementId {
    scoped("service-start", name.to_owned())
}
pub fn service_more(name: &str) -> ElementId {
    scoped("service-more", name.to_owned())
}
pub fn service(name: &str) -> ElementId {
    scoped("service", name.to_owned())
}
pub fn service_page(name: &str) -> ElementId {
    scoped("service-page", name.to_owned())
}
pub fn other_service(name: &str) -> ElementId {
    scoped("other-service", name.to_owned())
}
