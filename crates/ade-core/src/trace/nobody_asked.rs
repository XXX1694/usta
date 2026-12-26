use super::{TraceEvent, TracePayload};

const REFUSED_BY_CLAUDE: &str = "denied-";
const DONE_UNASKED: &str = "unasked-";

pub fn refused_by_claude(call: &str) -> String {
    format!("{REFUSED_BY_CLAUDE}{call}")
}

pub fn done_unasked(call: &str) -> String {
    format!("{DONE_UNASKED}{call}")
}

impl TraceEvent {
    pub fn was_asked(&self) -> bool {
        match &self.payload {
            TracePayload::Permission { request_id, .. } => {
                let nobody_asked = [REFUSED_BY_CLAUDE, DONE_UNASKED];
                !nobody_asked.iter().any(|by| request_id.starts_with(by))
            }
            TracePayload::Question { .. } => true,
            _ => false,
        }
    }
}
