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
}
