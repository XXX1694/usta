use std::time::Duration;

use ade_core::{AgentStatus, Cause, EventBus, TaskSession, TraceKind, TracePayload, Trouble};
use ade_words::Told;

use super::Live;
use super::asks::Ask;
use super::turn::Turn;
use crate::agent::Agent;
use crate::trouble::Failure;

const NOTICE_COMES_WITHIN: Duration = Duration::from_secs(10);
const WAIT_IS_STALE: &str = "quota_auto_resume_stale";
const WAIT_IS_OVER: &str = "quota_auto_resume_fired";
const SIGNED_IN: &str = "auth_success";
const FORM_IS_SENT: &str = "elicitation_response";
const PAGE_IS_DONE: &str = "elicitation_complete";

impl Live {
    pub(super) fn stop_failed(&mut self, by: &Agent, failure: &Failure<'_>, bus: &EventBus) {
        let trouble = failure.understood(
            self.session.model.as_deref(),
            self.session.plan,
            ade_core::time::now(),
        );
        let asked = self.waits_on(by);
        self.close_message(by, bus);
        self.turn_is_past(by, bus);
        let brief = trouble.cause.told();
        let text = trouble.said.clone().unwrap_or_default();
        let event = self
            .trace_by(by, TraceKind::Error, brief.clone())
            .with_payload(TracePayload::Text { text });
        bus.publish_trace(event.finished());
        if !by.is_main() {
            if asked {
                self.resume();
            }
            return;
        }
        self.turn = Turn::Over;
        self.forgets_the_pass();
        self.needs_you(brief);
        if !self.session.agent_status.is_ended() {
            self.session.trouble = Some(trouble);
        }
    }

    pub(super) fn goes_well(&mut self) {
        if !self.session.agent_status.is_ended() {
            self.session.trouble = None;
        }
    }

    pub(super) fn starts_clean(&mut self) {
        if self.session.trouble.is_some() && !self.session.agent_status.is_ended() {
            self.session.trouble = None;
            self.rest(Told::ConversationCleared);
        }
    }

    pub(super) fn has_room_again(&mut self) {
        self.trouble_is_over(|cause| *cause == Cause::ContextFull);
    }

    pub(super) fn hears_that_it_passed(&mut self, notice: &str) {
        match notice {
            WAIT_IS_STALE => self.trouble_is_over(|cause| matches!(cause, Cause::Limit(_))),
            WAIT_IS_OVER if self.is_limited() => self.busy(&Agent::Main, Told::GoesOnAfterTheLimit),
            FORM_IS_SENT | PAGE_IS_DONE => self.answered_in_the_terminal(),
            SIGNED_IN => self.trouble_is_over(Cause::needs_an_account),
            _ => {}
        }
    }

    fn is_limited(&self) -> bool {
        self.session
            .trouble
            .as_ref()
            .is_some_and(|trouble| matches!(trouble.cause, Cause::Limit(_)))
    }

    pub(super) fn asks_already(&self) -> bool {
        let asked_here = self
            .asked_lately
            .is_some_and(|asked| asked.elapsed() < NOTICE_COMES_WITHIN);
        asked_here
            || self.asks.iter().any(Ask::is_waiting)
            || self.session.agent_status != AgentStatus::Working
    }

    fn trouble_is_over(&mut self, applies: impl FnOnce(&Cause) -> bool) {
        if let Some(trouble) = &mut self.session.trouble
            && applies(&trouble.cause)
        {
            trouble.is_over = true;
        }
    }
}

pub(super) fn known_to_both(heard: &TaskSession, ours: &TaskSession) -> Option<Trouble> {
    let window_knows = heard.agent_status.is_ended() || ours.agent_status.is_ended();
    if window_knows {
        return heard.trouble.clone();
    }
    let mut known = ours.trouble.clone()?;
    known.is_over |= heard
        .trouble
        .as_ref()
        .is_some_and(|told| told.since == known.since && told.is_over);
    Some(known)
}
