use ade_core::SessionId;
use gpui_kit::{Context, EventEmitter, SharedString};

use super::Cockpit;

const NOT_TAKEN: &str = "The program did not take what you typed";
const NOT_READING: &str = "It is not reading now. Paste it again in a moment.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub key: SharedString,
    pub title: SharedString,
    pub message: SharedString,
}

impl Trouble {
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            message: message.into(),
        }
    }
}

impl EventEmitter<Trouble> for Cockpit {}

impl Cockpit {
    pub(super) fn report(&mut self, trouble: Trouble, cx: &mut Context<Self>) {
        cx.emit(trouble);
    }

    pub(super) fn was_not_typed(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let key = format!("not-typed-{session}");
        self.report(Trouble::new(key, NOT_TAKEN, NOT_READING), cx);
    }
}
