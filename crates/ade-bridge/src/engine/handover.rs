use ade_core::{EventBus, PermissionDecision, TraceEvent, TracePayload};

use super::Live;
use super::asks::{Ask, NEEDS_THE_TERMINAL, decided};
use super::gates::Checks;
use super::questions::{QUESTION_IN_TERMINAL, hand_over};
use crate::agent::Agent;
use crate::event::ToolCall;
use crate::visit::Visit;

fn moved_to_the_terminal(event: &TraceEvent) -> TraceEvent {
    let mut moved = event.clone();
    if let TracePayload::Permission {
        asked: Some(asked), ..
    } = &mut moved.payload
    {
        asked.in_terminal = true;
    }
    moved
}

impl Live {
    pub(super) fn abandon(
        &mut self,
        visit: &Visit,
        expired: bool,
        checks: &Checks,
        bus: &EventBus,
    ) {
        let Some(pending) = self
            .asks
            .iter_mut()
            .find(|pending| pending.visit() == visit)
        else {
            return;
        };
        let waits = match pending {
            Ask::Permission {
                event,
                answer,
                in_terminal,
                ..
            } => {
                if answer.take().is_none() {
                    return;
                }
                *in_terminal = expired;
                **event = if expired {
                    moved_to_the_terminal(event)
                } else {
                    decided(event, PermissionDecision::Cancelled)
                };
                bus.publish_trace(TraceEvent::clone(event));
                expired.then_some(NEEDS_THE_TERMINAL)
            }
            Ask::Questions {
                items,
                answer,
                in_terminal,
                ..
            } => {
                let was_held = answer.take().is_some();
                if *in_terminal || !(was_held || expired) {
                    return;
                }
                if !expired {
                    checks.look_again(self.session.id, visit.clone());
                    return;
                }
                *in_terminal = true;
                for item in items {
                    hand_over(item);
                    bus.publish_trace(item.event.clone());
                }
                Some(QUESTION_IN_TERMINAL)
            }
        };
        match waits {
            Some(attention) => self.needs_you(attention),
            None => self.resume(),
        }
    }

    pub(super) fn moves_on(&mut self, by: &Agent, call: &ToolCall, bus: &EventBus) {
        let is_past = |ask: &mut Ask| {
            matches!(ask, Ask::Permission { by: asker, tool_name, tool_input, in_terminal: true, .. }
                if asker == by && !(*tool_name == call.tool_name && *tool_input == call.tool_input))
        };
        let past: Vec<Ask> = self.asks.extract_if(.., is_past).collect();
        for ask in &past {
            if let Ask::Permission { event, .. } = ask {
                bus.publish_trace(decided(event, PermissionDecision::Cancelled));
            }
        }
        if !past.is_empty() {
            self.resume();
        }
    }
}
