use ade_core::SessionId;
use ade_host::LONGEST_TYPED;
use ade_words::say;
use gpui_kit::{Context, EventEmitter, SharedString};

use super::Cockpit;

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

    pub(super) fn was_not_typed(&mut self, session: SessionId, bytes: u64, cx: &mut Context<Self>) {
        let key = format!("not-typed-{session}");
        let why = match usize::try_from(bytes).is_ok_and(|bytes| bytes < LONGEST_TYPED) {
            true => say::host::not_reading(),
            false => say::host::too_long(),
        };
        self.report(Trouble::new(key, say::host::not_taken(), why), cx);
    }
}
