use ade_core::SessionId;
use gpui_kit::{ElementId, SharedString};

pub const COMPOSER: &str = "composer";
pub const COMPOSER_MODE: &str = "composer-mode";
pub const COMPOSER_SEND: &str = "composer-send";
pub const COMPOSER_STOP: &str = "composer-stop";
pub const COMPOSER_MODEL: &str = "composer-model";
pub const COMPOSER_EFFORT: &str = "composer-effort";
pub const COMPOSER_PLUS: &str = "composer-plus";
pub const COMPOSER_GOAL_CANCEL: &str = "composer-goal-cancel";
pub const COMPOSER_GOAL: &str = "composer-goal";
pub const QUEUE: &str = "composer-queue";
pub const QUEUE_SEND: &str = "composer-queue-send";

pub fn queued(session: SessionId, at: usize) -> ElementId {
    ElementId::Name(SharedString::from(format!("queued-{session}-{at}")))
}

pub fn queued_remove(session: SessionId, at: usize) -> ElementId {
    ElementId::Name(SharedString::from(format!("queued-remove-{session}-{at}")))
}
