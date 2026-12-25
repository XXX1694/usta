use gpui_kit::{Context, KeyDownEvent, Window};

use super::Bar;

const BACK: &str = "up";
const ON: &str = "down";

fn step_of(key: &str) -> &str {
    match key {
        "left" => BACK,
        "right" => ON,
        other => other,
    }
}

impl Bar {
    pub fn takes_the_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.walk.focus().clone();
        if !focus.is_focused(window) {
            self.came_from = window.focused(cx).map(|held| held.downgrade());
        }
        window.focus(&focus, cx);
        cx.notify();
    }

    fn gives_the_keyboard_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.came_from.take().and_then(|held| held.upgrade());
        let page = self.cockpit.read(cx).page_focus().clone();
        window.focus(&before.unwrap_or(page), cx);
    }

    pub(super) fn walked(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.walk.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            self.gives_the_keyboard_back(window, cx);
        } else if !self.walk.step(step_of(key)) {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }
}
