use std::sync::Arc;

use ade_core::{BusEvent, BusRecv, Crossing, PermissionDecision, UserReply, Way, WindowId};

use super::{Bridge, Known, Shown, Windows, held, may_come, notes};
use crate::clerk::Clerk;
use crate::lamp::{NO_ANSWER, Roll};
use crate::outbox::Outbox;

async fn watches(mut crossing: Crossing, shown: Shown) {
    loop {
        match crossing.leaves().await {
            BusRecv::Event(event) => notes(&shown, &event),
            BusRecv::Lagged(_) => {}
            BusRecv::Closed => return,
        }
    }
}

fn is_written_down(reply: &UserReply) {
    let session = reply.session_id();
    match reply {
        UserReply::Permission {
            decision: PermissionDecision::Deny,
            ..
        } => tracing::info!(%session, "the sign in the menu bar denied a request"),
        UserReply::Permission { .. } => {
            tracing::info!(%session, "the sign in the menu bar allowed a request");
        }
        _ => tracing::info!(%session, "the sign in the menu bar answered a question"),
    }
}

fn may_be_answered(event: &BusEvent, shown: &Shown, roll: &Roll) -> Result<(), &'static str> {
    let BusEvent::Reply(reply) = event else {
        return Err(NO_ANSWER);
    };
    roll.takes(reply)?;
    may_come(event, shown)?;
    is_written_down(reply);
    Ok(())
}

impl Windows {
    pub(crate) fn hears_the_lamp(&self, lamp: WindowId, outbox: &Arc<Outbox>) {
        let mut all = held(&self.all);
        let crossing = self.bus.crossing(Way::ToAWindow);
        let arrives = crossing.arrives();
        let shown = Shown::default();
        self.cards
            .are_told(|card| notes(&shown, &BusEvent::Trace(card)));
        let bridge = Bridge {
            arrives,
            outbox: Arc::clone(outbox),
            carries: tokio::spawn(watches(crossing, Arc::clone(&shown))),
            shown,
        };
        let known = Known {
            bridge: Some(bridge),
            ..Known::default()
        };
        all.known.insert(lamp, known);
    }

    pub(crate) fn answers(
        &self,
        lamp: WindowId,
        (number, written): (u64, &[u8]),
        roll: &Roll,
        clerk: &Clerk,
    ) -> Result<u64, &'static str> {
        let may = |event: &BusEvent, shown: &Shown| may_be_answered(event, shown, roll);
        let taken = self.takes(Some(lamp), (number, written), clerk, may);
        if let Err(why) = taken {
            tracing::warn!(
                why,
                "the sign in the menu bar said what the host does not take"
            );
        }
        taken
    }

    pub(crate) fn forgets(&self, lamp: WindowId) {
        held(&self.all).known.remove(&lamp);
    }
}

#[cfg(test)]
mod tests;
