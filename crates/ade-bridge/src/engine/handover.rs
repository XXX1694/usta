use ade_core::{EventBus, PermissionDecision, Settled, TraceEvent, TracePayload};
use ade_words::Told;

use super::Live;
use super::answers::decided;
use super::asks::Ask;
use super::gates::Checks;
use super::questions::hand_over;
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
                    {
                        let how = Some(Settled::Elsewhere);
                        decided(event, PermissionDecision::Cancelled, how)
                    }
                };
                bus.publish_trace(TraceEvent::clone(event));
                expired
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
                true
            }
        };
        match waits {
            true => self.needs_you(Told::WaitsInTheTerminal),
            false => self.resume(),
        }
    }
}
