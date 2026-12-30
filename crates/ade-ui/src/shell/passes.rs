use gpui_kit::{AppContext as _, Context, Entity, KeyUpEvent, Window};

use super::Shell;
use crate::cockpit::Cockpit;
use crate::panel::Panel;
use crate::session::SessionView;
use crate::triage::Triage;

impl Shell {
    pub fn triage(&self) -> &Entity<Triage> {
        &self.triage
    }

    pub(super) fn follows_the_triage(
        (cockpit, session, panel): (&Entity<Cockpit>, &Entity<SessionView>, &Entity<Panel>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Triage> {
        let triage = cx.new(|cx| Triage::new(cockpit, session, panel, window, cx));
        session.update(cx, |session, cx| session.takes_part_in(&triage, cx));
        triage
    }

    pub(super) fn lets_go_of_a_key(
        &mut self,
        event: &KeyUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.triage
            .update(cx, |triage, _| triage.a_key_is_let_go(event));
        if event.keystroke.key == "f4" {
            self.session.update(cx, |session, cx| {
                session.voice_key_up(event, window, cx);
            });
        }
    }
}
