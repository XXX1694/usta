use super::{REFUSED_BY_CLAUDE, Settled, TraceEvent, TracePayload};

impl TraceEvent {
    pub fn is_a_card(&self) -> bool {
        matches!(
            self.payload,
            TracePayload::Permission { .. } | TracePayload::Question { .. }
        )
    }

    pub fn awaits_user(&self) -> bool {
        matches!(
            self.payload,
            TracePayload::Permission { decision: None, .. }
                | TracePayload::Question { answer: None, .. }
        )
    }

    pub fn waits_in_terminal(&self) -> bool {
        match &self.payload {
            TracePayload::Permission {
                decision: None,
                asked: Some(asked),
                ..
            } => asked.in_terminal,
            TracePayload::Question {
                answer: None,
                options,
                settled,
                ..
            } => options.is_empty() || *settled == Some(Settled::Elsewhere),
            _ => false,
        }
    }

    pub fn settled_by(&self) -> Option<Settled> {
        match self.payload {
            TracePayload::Permission { settled, .. } | TracePayload::Question { settled, .. } => {
                settled
            }
            _ => None,
        }
    }

    pub fn is_shown_elsewhere(&self) -> bool {
        self.awaits_user() && self.settled_by() == Some(Settled::Elsewhere)
    }

    pub fn is_left_open(&self) -> bool {
        let is_a_request = matches!(self.payload, TracePayload::Permission { .. });
        self.awaits_user() || is_a_request && self.settled_by() == Some(Settled::Sent)
    }

    pub fn was_asked(&self) -> bool {
        match &self.payload {
            TracePayload::Permission { request_id, .. } => {
                !request_id.starts_with(REFUSED_BY_CLAUDE)
            }
            TracePayload::Question { .. } => true,
            _ => false,
        }
    }
}
