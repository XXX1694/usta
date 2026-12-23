use ade_core::{Cause, EventBus, TaskSession, TraceKind, TracePayload, Trouble};

use super::Live;
use super::turn::Turn;
use crate::agent::Agent;
use crate::trouble::Failure;

const CLEARED: &str = "Conversation cleared";
const WAIT_IS_STALE: &str = "quota_auto_resume_stale";
const WAIT_IS_OFF: &str = "quota_auto_resume_disabled";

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
        let brief = trouble.cause.brief();
        let text = trouble.said.clone().unwrap_or_default();
        let event = self
            .trace_by(by, TraceKind::Error, brief)
            .with_payload(TracePayload::Text { text });
        bus.publish_trace(event.finished());
        if !by.is_main() {
            if asked {
                self.resume();
            }
            return;
        }
        self.turn = Turn::Over;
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
            self.rest(CLEARED);
        }
    }

    pub(super) fn has_room_again(&mut self) {
        self.trouble_is_over(|cause| *cause == Cause::ContextFull);
    }

    pub(super) fn hears_of_the_wait(&mut self, notice: &str) {
        match notice {
            WAIT_IS_STALE => self.trouble_is_over(|cause| matches!(cause, Cause::Limit(_))),
            WAIT_IS_OFF => {
                if let Some(trouble) = &mut self.session.trouble {
                    trouble.waits_alone = false;
                }
            }
            _ => {}
        }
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
    let known = if window_knows { heard } else { ours };
    known.trouble.clone()
}
