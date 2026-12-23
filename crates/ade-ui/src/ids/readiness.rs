use gpui_kit::ElementId;

use super::scoped;

pub const STEP: &str = "readiness-step";
pub const STEP_COMMAND: &str = "readiness-step-command";
pub const STEP_STATE: &str = "readiness-step-state";
pub const STEP_AGAIN: &str = "readiness-step-again";
pub const STEP_CANCEL: &str = "readiness-step-cancel";

pub const WELCOME_CLAUDE: &str = "welcome-claude";
pub const WELCOME_ACCOUNT: &str = "welcome-account";
pub const WELCOME_PROJECT: &str = "welcome-project";
pub const WELCOME_INSTALL: &str = "welcome-install";
pub const WELCOME_SIGN_IN: &str = "welcome-sign-in";
pub const WELCOME_CONSOLE: &str = "welcome-console";
pub const WELCOME_DEMO: &str = "welcome-demo";
pub const WELCOME_MESSAGE: &str = "welcome-message";
pub const WELCOME_SEND: &str = "welcome-send";

pub const FIRST_TASKS: &str = "first-tasks";

pub fn first_task(at: usize) -> ElementId {
    scoped("first-task", at.to_string())
}

pub const DEMO_STRIP: &str = "demo-strip";
pub const DEMO_LEAVE: &str = "demo-leave";
