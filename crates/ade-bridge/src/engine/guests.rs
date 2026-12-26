use ade_core::deeds;
use ade_core::{Can, EventBus, PermissionDecision, TraceKind, TracePayload, done_unasked};
use ade_words::Told;

use super::Live;
use super::asks::in_brief;
use crate::agent::Agent;
use crate::describe::{detail, said_line};
use crate::event::ToolCall;

const SUMMARY: usize = 120;

impl Live {
    pub(super) fn thinks(&mut self, thought: &str, text: &str, bus: &EventBus) {
        self.close_message(&Agent::Main, bus);
        let known = self.thought.take().filter(|(known, _)| known == thought);
        let row = known.map_or_else(|| self.trace(TraceKind::Thought, ""), |(_, row)| row);
        let row = row.with_summary(said_line(text, SUMMARY));
        let row = row.with_payload(TracePayload::Text {
            text: text.to_owned(),
        });
        self.thought = Some((thought.to_owned(), row.clone()));
        bus.publish_trace(row.finished());
        self.busy(&Agent::Main, Told::Thinking);
    }

    pub(super) fn did_unasked(&mut self, call: &ToolCall, bus: &EventBus) {
        self.close_message(&Agent::Main, bus);
        let tool = deeds::label(&call.tool_name);
        let what = detail(&call.tool_name, &call.tool_input);
        let said = in_brief(Told::DidWithoutAsking { what: what.clone() });
        let row = self.trace(TraceKind::Permission, said);
        let row = row.with_payload(TracePayload::Permission {
            request_id: done_unasked(call.tool_use_id.as_deref().unwrap_or(&tool)),
            tool,
            detail: what,
            asked: None,
            decision: Some(PermissionDecision::NotAsked),
            settled: None,
        });
        bus.publish_trace(row.finished());
    }

    pub(super) fn guest_can(&mut self, can: Can) {
        if let Some(guest) = &mut self.session.guest {
            guest.can.learns(can);
        }
    }

    pub(super) fn asked_oddly(&mut self, what: String, bus: &EventBus) {
        self.close_message(&Agent::Main, bus);
        let row = self.trace(TraceKind::Error, Told::AskedOddly);
        let row = row.with_payload(TracePayload::Text { text: what });
        bus.publish_trace(row.finished());
    }
}
