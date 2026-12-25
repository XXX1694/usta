use gpui_kit::Context;

use super::SessionView;

impl SessionView {
    pub fn stop_agent(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(session) = self.cockpit.read(cx).shown_session() else {
            return false;
        };
        let stopped = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.interrupt(session, cx));
        if stopped {
            self.hold_queue(session, cx);
            cx.notify();
        }
        stopped
    }
}
