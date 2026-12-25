use ade_core::SessionId;
use ade_words as say;
use gpui_kit::Context;

use crate::cockpit::Wait;
use crate::session::SessionView;

pub(super) fn goes_when(wait: Wait, is_a_guest: bool) -> &'static str {
    match wait {
        Wait::Start if is_a_guest => say::guests::goes_when_it_is_ready_later(),
        Wait::Start => say::session::goes_when_claude_code_is(),
        Wait::Setup => say::session::goes_when_setup_is(),
        Wait::Return => say::session::goes_when_session_runs_again(),
        Wait::Question => say::session::goes_after_you_answer_in(),
        Wait::SignIn => say::session::goes_after_you_sign(),
        Wait::Reset => say::session::goes_with_continue_after(),
        Wait::Look | Wait::Answer => say::session::goes_when_claude_code_answers(),
    }
}

impl SessionView {
    pub(super) fn goes_when(&self, session: SessionId, cx: &Context<Self>) -> Option<&'static str> {
        let cockpit = self.cockpit.read(cx);
        let wait = cockpit.waits_for(session, cx)?;
        Some(goes_when(wait, cockpit.is_a_guest(session)))
    }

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
            Some(wait) => Some(goes_when(wait, cockpit.is_a_guest(session))),
            None if works => Some(say::session::goes_when_agent_finishes()),
            None => self
                .queue_goes_first(session, cx)
                .then_some(say::session::goes_after_queued_ones()),
        }
    }
}
