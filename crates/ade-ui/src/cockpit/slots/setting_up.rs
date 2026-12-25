use ade_core::SessionId;
use ade_words as say;
use gpui_kit::{App, Context};

use crate::cockpit::{Cockpit, Trouble};
use crate::terminals::SETUP_TAB;

enum Setup {
    Runs,
    Done,
    Failed,
}

impl Cockpit {
    pub(in crate::cockpit) fn waits_for_its_setup(&self, session: SessionId) -> bool {
        self.slots.set_up_first.contains(&session)
    }

    fn first_setup_of(&self, session: SessionId, cx: &App) -> Setup {
        let terminals = self.terminals.read(cx);
        let Some(tab) = terminals.named(session, SETUP_TAB) else {
            return Setup::Done;
        };
        let view = tab.view.read(cx);
        match (view.has_ended(), view.went_well()) {
            (false, _) => Setup::Runs,
            (true, true) => Setup::Done,
            (true, false) => Setup::Failed,
        }
    }

    pub(in crate::cockpit) fn follow_the_setups(&mut self, cx: &mut Context<Self>) {
        let sessions: Vec<SessionId> = self.slots.set_up_first.iter().copied().collect();
        for session in sessions {
            let setup = self.first_setup_of(session, cx);
            if matches!(setup, Setup::Runs) {
                continue;
            }
            self.slots.set_up_first.remove(&session);
            if matches!(setup, Setup::Failed) {
                cx.emit(Trouble::new(
                    format!("setup-{session}"),
                    say::new_session::setup_failed(),
                    say::new_session::setup_failed_told(),
                ));
            }
            cx.notify();
        }
    }
}
