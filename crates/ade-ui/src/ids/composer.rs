use ade_core::SessionId;
use gpui_kit::{ElementId, SharedString};

pub const COMPOSER: &str = "composer";
pub const COMPOSER_BEGINS: &str = "composer-begins";
pub const COMPOSER_ANSWER_KEYS: &str = "composer-answer-keys";
pub const COMPOSER_SEND: &str = "composer-send";
pub const COMPOSER_AT_ONCE: &str = "composer-at-once";
pub const COMPOSER_STOP: &str = "composer-stop";
pub const COMPOSER_CHOICES: &str = "composer-choices";
pub const CHOICES_POPOVER: &str = "choices-popover";
pub const CHOICES: &str = "choices";
pub const CHOICES_MODEL: &str = "choices-model";
pub const CHOICES_MODE: &str = "choices-mode";
pub const COMPOSER_MAY_NOT_ASK: &str = "composer-may-not-ask";
pub const COMPOSER_PLUS: &str = "composer-plus";
pub const COMPOSER_MIC: &str = "composer-mic";
pub const COMPOSER_MIC_MARK: &str = "composer-mic-mark";
pub const COMPOSER_VOICE: &str = "composer-voice";
pub const COMPOSER_VOICE_CANCEL: &str = "composer-voice-cancel";
pub const COMPOSER_GOAL_SIGN: &str = "composer-goal-sign";
pub const COMPOSER_GOAL_CANCEL: &str = "composer-goal-cancel";
pub const COMPOSER_CHANGING: &str = "composer-changing";
pub const COMPOSER_CHANGING_EARLIER: &str = "composer-changing-earlier";
pub const COMPOSER_LEAVE_AS_IT_WAS: &str = "composer-leave-as-it-was";
pub const JUMP_TO_LATEST: &str = "jump-to-latest";
pub const CHAT_FIND: &str = "chat-find";
pub const CHAT_FIND_WORDS: &str = "chat-find-words";
pub const CHAT_FIND_COUNT: &str = "chat-find-count";
pub const CHAT_FIND_BEFORE: &str = "chat-find-before";
pub const CHAT_FIND_AFTER: &str = "chat-find-after";
pub const CHAT_FIND_CLOSE: &str = "chat-find-close";
pub const CHAT_FIND_CALLS: &str = "chat-find-calls";
pub const CHAT_CALLS: &str = "chat-calls";
pub const CHAT_CALLS_COUNT: &str = "chat-calls-count";
pub const CHAT_CALLS_SERVER: &str = "chat-calls-server";
pub const CHAT_CALLS_FAILED: &str = "chat-calls-failed";
pub const CHAT_CALLS_CLOSE: &str = "chat-calls-close";
pub const CHAT_CALLS_LIST: &str = "chat-calls-list";
pub const CHAT_CALLS_NONE: &str = "chat-calls-none";
pub const CHAT_CALLS_KEYS: &str = "chat-calls-keys";
pub const QUEUE: &str = "composer-queue";
pub const QUEUE_CAPTION: &str = "composer-queue-caption";
pub const QUEUE_AT_ONCE: &str = "composer-queue-at-once";
pub const QUEUE_SEND: &str = "composer-queue-send";

pub fn queued(session: SessionId, id: u64) -> ElementId {
    ElementId::Name(SharedString::from(format!("queued-{session}-{id}")))
}

pub fn queued_remove(session: SessionId, id: u64) -> ElementId {
    ElementId::Name(SharedString::from(format!("queued-remove-{session}-{id}")))
}

pub fn voice_part(place: &ElementId, part: &'static str) -> ElementId {
    ElementId::NamedChild(place.clone().into(), part.into())
}
