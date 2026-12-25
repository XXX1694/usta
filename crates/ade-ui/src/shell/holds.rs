use gpui_kit::{Context, ModifiersChangedEvent, Subscription, Window};

use super::Shell;
use crate::look::shelf;

impl Shell {
    pub(super) fn holds_a_key(
        &mut self,
        event: &ModifiersChangedEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_down = event.modifiers.platform;
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.hold_command(is_down, cx));
    }

    pub(super) fn lets_go_of_command(window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                shelf::look_again(cx);
            } else {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.hold_command(false, cx));
            }
        })
    }
}
