use ade_core::SessionId;
use gpui_kit::Context;

use crate::cockpit::Wait;
use crate::session::SessionView;

const GOES_AFTER_WORK: &str = "goes when the agent finishes";
const GOES_AFTER_OTHERS: &str = "goes after the queued ones";

pub(super) fn goes_when(wait: Wait) -> &'static str {
    match wait {
        Wait::Start => "goes when Claude Code is ready",
        Wait::Setup => "goes when the setup is done",
        Wait::Return => "goes when the session runs again",
        Wait::Question => "goes after you answer in the terminal",
        Wait::SignIn => "goes after you sign in",
        Wait::Reset => "goes with Continue, after the reset",
        Wait::Look | Wait::Answer => "goes when Claude Code answers again",
    }
}

impl SessionView {
    pub(in crate::session) fn comes_back(&self, session: SessionId, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        let is_well = cockpit
            .state()
            .session(session)
            .is_some_and(|session| session.trouble.is_none());
        is_well && cockpit.waits_for(session, cx) == Some(Wait::Return)
    }

    pub(in crate::session) fn goes_later(
        &self,
        session: SessionId,
        cx: &Context<Self>,
    ) -> Option<&'static str> {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        let works = known.is_some_and(|session| session.main_agent_works());
        match cockpit.waits_for(session, cx) {
            Some(wait) => Some(goes_when(wait)),
            None if works => Some(GOES_AFTER_WORK),
            None => self
                .queue_goes_first(session, cx)
                .then_some(GOES_AFTER_OTHERS),
        }
    }
}
