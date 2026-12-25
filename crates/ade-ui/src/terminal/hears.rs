use gpui_kit::{Context, FocusHandle, Subscription, Window, WindowId};

use super::{Link, TerminalView};

pub(super) struct Hears {
    window: WindowId,
    _changes: [Subscription; 2],
}

impl Hears {
    pub(super) fn focus_of(
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<TerminalView>,
    ) -> Self {
        Self {
            window: window.window_handle().window_id(),
            _changes: [
                cx.on_focus(focus, window, |this, _, cx| this.focus_changed(true, cx)),
                cx.on_blur(focus, window, |this, _, cx| this.focus_changed(false, cx)),
            ],
        }
    }
}

impl TerminalView {
    pub(crate) fn stands_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.hears.window != window.window_handle().window_id() {
            self.hears = Hears::focus_of(&self.focus, window, cx);
        }
    }

    fn focus_changed(&mut self, focused: bool, cx: &mut Context<Self>) {
        if let Link::Live(terminal) = &self.link {
            terminal.focus(focused);
        }
        if !focused {
            self.marked.clear();
        }
        cx.notify();
    }
}
