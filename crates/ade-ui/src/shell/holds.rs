use gpui_kit::{Context, ModifiersChangedEvent, Window};

use super::Shell;

impl Shell {
    pub(super) fn holds_a_key(
        &mut self,
        event: &ModifiersChangedEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let counts = event.modifiers.platform;
        self.cockpit.update(cx, |cockpit, cx| match counts {
            true => cockpit.hold_the_list(cx),
            false => cockpit.let_the_list_go(cx),
        });
    }
}
