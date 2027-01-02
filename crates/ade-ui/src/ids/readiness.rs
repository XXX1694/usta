use gpui_kit::ElementId;

use super::scoped;

pub const STEP: &str = "readiness-step";
pub const STEP_TITLE: &str = "readiness-step-title";
pub const STEP_TERMINAL: &str = "readiness-step-terminal";
pub const STEP_COMMAND: &str = "readiness-step-command";
pub const STEP_STATE: &str = "readiness-step-state";
pub const STEP_SLOW: &str = "readiness-step-slow";
pub const STEP_COPY: &str = "readiness-step-copy";
pub const STEP_WAITED: &str = "readiness-step-waited";
pub const STEP_AGAIN: &str = "readiness-step-again";
pub const STEP_CANCEL: &str = "readiness-step-cancel";

pub const WELCOME_TITLE: &str = "welcome-title";
pub const WELCOME_NOTE: &str = "welcome-note";
pub const WELCOME_PATH: &str = "welcome-path";
pub const WELCOME_INSTALL: &str = "welcome-install";
pub const WELCOME_SIGN_IN: &str = "welcome-sign-in";
pub const WELCOME_CONSOLE: &str = "welcome-console";
pub const WELCOME_GO_ON: &str = "welcome-go-on";
pub const WELCOME_DEMO: &str = "welcome-demo";
pub const MEND_COPY: &str = "mend-copy";

pub fn welcome_place(name: &str) -> ElementId {
    scoped("welcome-place", name.to_owned())
}

pub const FIRST_TASKS: &str = "first-tasks";

pub fn first_task(at: usize) -> ElementId {
    scoped("first-task", at.to_string())
}

pub const DEMO_STRIP: &str = "demo-strip";
pub const DEMO_LEAVE: &str = "demo-leave";
pub const DEMO_AGAIN: &str = "demo-again";
pub const DEMO_TOLD: &str = "demo-told";

pub fn demo_act(at: usize) -> ElementId {
    ElementId::from(("demo-act", at))
}
