use gpui_kit::{Context, ModifiersChangedEvent, Subscription, Window};

use super::Shell;
use crate::look::shelf;
use crate::{layout_memory, stray};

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
            let is_here = window.is_window_active();
            let left_at = this.cockpit.update(cx, |cockpit, cx| match is_here {
                true => {
                    cockpit.comes_back(cx);
                    None
                }
                false => {
                    cockpit.hold_command(false, cx);
                    Some(cockpit.leaves(cx).timestamp_millis())
                }
            });
            layout_memory::change(cx, |kept| kept.left_at = left_at);
            if is_here {
                shelf::look_again(cx);
            }
        })
    }

    pub(super) fn keeps_the_keyboard(window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.on_focus_lost(window, |this, window, cx| {
            stray::the_keyboard_lost_its_place(cx);
            let page = this.cockpit.read(cx).page_focus().clone();
            window.focus(&page, cx);
        })
    }
}
