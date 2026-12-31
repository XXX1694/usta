use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{EventId, ServerCall, TraceEvent};
use ade_words::{Tongue, tongue};

use crate::call_told;
use crate::detail::DetailLine;

const MOST_KEPT: usize = 64;

#[derive(Clone)]
pub(super) struct ToldCall {
    pub lines: Rc<Vec<DetailLine>>,
    pub is_cut: bool,
}

struct Kept {
    event: Arc<TraceEvent>,
    limit: usize,
    tongue: Tongue,
    told: ToldCall,
}

#[derive(Default)]
pub(super) struct ToldCalls {
    kept: RefCell<HashMap<EventId, Kept>>,
}

impl ToldCalls {
    pub fn told(&self, event: &Arc<TraceEvent>, limit: usize) -> Option<ToldCall> {
        let call = ServerCall::of(event)?;
        let tongue = tongue();
        let mut kept = self.kept.borrow_mut();
        let is_it = |kept: &&Kept| {
            Arc::ptr_eq(&kept.event, event) && kept.limit == limit && kept.tongue == tongue
        };
        if let Some(known) = kept.get(&event.id).filter(is_it) {
            return Some(known.told.clone());
        }
        let told = ToldCall {
            lines: Rc::new(call_told::lines(&call, event.subagent(), limit)),
            is_cut: call_told::is_cut(&call),
        };
        if kept.len() >= MOST_KEPT {
            kept.clear();
        }
        let now = Kept {
            event: event.clone(),
            limit,
            tongue,
            told: told.clone(),
        };
        kept.insert(event.id, now);
        Some(told)
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{SessionId, Stage, ToolStatus, TraceKind, TracePayload};
    use serde_json::json;

    use super::*;

    fn call(output: Option<&str>) -> TraceEvent {
        let session = SessionId::new();
        let event = TraceEvent::new(
            session,
            Stage::Direct,
            "claude",
            TraceKind::ToolCall,
            "Said",
        );
        event.with_payload(TracePayload::Tool {
            tool: "docs: write".to_owned(),
            input: json!({ "text": "long" }),
            output: output.map(str::to_owned),
            status: ToolStatus::Completed,
        })
    }

    #[test]
    fn a_call_is_read_once_until_it_or_its_length_changes() {
        let calls = ToldCalls::default();
        let mut event = Arc::new(call(None));
        let first = calls.told(&event, 28).unwrap().lines;
        assert!(Rc::ptr_eq(&first, &calls.told(&event, 28).unwrap().lines));
        let whole = calls.told(&event, 2_000).unwrap().lines;
        assert!(!Rc::ptr_eq(&first, &whole));
        let answered = Arc::make_mut(&mut event);
        answered.payload = call(Some("came back")).payload;
        let after = calls.told(&event, 2_000).unwrap().lines;
        assert!(after.iter().any(|line| line.text == "came back"));
    }

    #[test]
    fn only_so_many_calls_are_kept() {
        let calls = ToldCalls::default();
        for _ in 0..MOST_KEPT * 2 {
            calls.told(&Arc::new(call(None)), 28).unwrap();
        }
        assert!(calls.kept.borrow().len() <= MOST_KEPT);
    }
}
