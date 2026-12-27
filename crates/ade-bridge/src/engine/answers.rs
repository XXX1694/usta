use ade_core::{
    EventBus, PermissionDecision, PermissionMode, Picks, QuestionAnswer, Settled, TraceEvent,
    TracePayload, UserReply,
};

use tokio::time::Instant;

use super::Live;
use super::asks::{Ask, Chose, NOT_ALLOWED, asked_as};
use super::running::{Outcome, settled};
use super::verdict::permission_answer;
use crate::asked::PLAN_TOOL;

pub(super) fn is_a_leave(decision: PermissionDecision) -> bool {
    !matches!(
        decision,
        PermissionDecision::Deny | PermissionDecision::Cancelled
    )
}

pub(super) fn decided(
    event: &TraceEvent,
    decision: PermissionDecision,
    settled: Option<Settled>,
) -> TraceEvent {
    let payload = match event.payload.clone() {
        TracePayload::Permission {
            request_id,
            tool,
            detail,
            ..
        } => TracePayload::Permission {
            request_id,
            tool,
            detail,
            asked: None,
            decision: Some(decision),
            settled,
        },
        other => other,
    };
    event.clone().with_payload(payload).finished()
}

pub(super) fn answered(event: &TraceEvent, given: Chose, settled: Option<Settled>) -> TraceEvent {
    let answer = match given {
        Chose::One(index) => QuestionAnswer::Chosen { index },
        Chose::Several(picks) => QuestionAnswer::Chosen {
            index: picks.first().unwrap_or_default(),
        },
        Chose::Skipped => QuestionAnswer::Skipped,
    };
    let picked = match given {
        Chose::Several(picks) => picks,
        Chose::One(_) | Chose::Skipped => Picks::default(),
    };
    let payload = match event.payload.clone() {
        TracePayload::Question {
            request_id,
            question,
            options,
            several,
            ..
        } => TracePayload::Question {
            request_id,
            question,
            options,
            several: several.map(|_| picked),
            answer: Some(answer),
            about: Vec::new(),
            settled,
        },
        other => other,
    };
    event.clone().with_payload(payload).finished()
}

impl Live {
    pub(super) fn is_answered_as(&self) -> Settled {
        match self.session.phone.link.is_on() {
            true => Settled::Sent,
            false => Settled::Here,
        }
    }

    pub(super) fn reply(&mut self, reply: &UserReply, bus: &EventBus) {
        match reply {
            UserReply::Permission {
                request_id,
                decision,
                reason,
                ..
            } => self.permission_reply(request_id, *decision, reason.as_deref(), bus),
            UserReply::Question {
                request_id, answer, ..
            } => self.question_reply(request_id, Chose::from(*answer), bus),
            UserReply::Several {
                request_id, picks, ..
            } => self.question_reply(request_id, Chose::Several(*picks), bus),
            UserReply::PermissionMode { mode, .. } => self.ask_mode(*mode),
            UserReply::HasTextOf { strangers, .. } => self.meets(strangers),
            UserReply::TrustsTheText { .. } => self.trusts_the_text(),
            UserReply::AsksInTerminal { .. } => self.was_seen_to_ask(),
            UserReply::AnsweredInTerminal { .. } => {
                self.were_answered_elsewhere(bus);
                self.answered_in_the_terminal();
            }
            UserReply::Phone { news, .. } => self.hears_of_the_phone(news),
        }
    }

    fn permission_reply(
        &mut self,
        request_id: &str,
        decision: PermissionDecision,
        reason: Option<&str>,
        bus: &EventBus,
    ) {
        let how = match is_a_leave(decision) {
            true => self.is_answered_as(),
            false => Settled::Here,
        };
        let found = self.asks.iter_mut().find(|ask| {
            matches!(ask, Ask::Permission { event, answer: Some(answer), .. }
                if asked_as(event) == Some(request_id) && !answer.is_closed())
        });
        let Some(Ask::Permission {
            by,
            tool_name,
            tool_input,
            suggestions,
            event,
            answer,
            said,
            said_at,
            ..
        }) = found
        else {
            return;
        };
        let plan = (tool_name == PLAN_TOOL).then(|| tool_input.clone());
        let verdict = permission_answer(decision, reason, suggestions, plan);
        let is_taken = answer
            .take()
            .is_some_and(|answer| answer.send(verdict).is_ok());
        **event = match is_taken {
            true => decided(event, decision, Some(how)),
            false => decided(
                event,
                PermissionDecision::Cancelled,
                Some(Settled::Elsewhere),
            ),
        };
        bus.publish_trace(TraceEvent::clone(event));
        if is_taken {
            (*said, *said_at) = (Some(decision), Some(Instant::now()));
            if decision == PermissionDecision::Deny
                && let Some(row) = self.tools.end_same(by, tool_name, tool_input)
            {
                let refused = Outcome::Failed(NOT_ALLOWED.to_owned());
                bus.publish_trace(settled(row, refused));
            }
            if decision == PermissionDecision::AllowInAuto {
                self.ask_mode(PermissionMode::Auto);
            }
        }
        self.resume();
    }
}
