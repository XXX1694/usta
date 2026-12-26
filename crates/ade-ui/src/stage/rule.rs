use ade_core::deeds::OFFERS_A_RULE;
use ade_core::{
    BusEvent, BusRecv, SessionId, Stage, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use gpui_kit::Context;
use serde_json::json;

use crate::cockpit::Cockpit;

const AGENT: &str = "usta";
const RULE: &str = "Money is counted in cents and rounded only where it is shown.";
const SAID: [&str; 2] = [
    "count in cents, round when you show it",
    "you rounded in the model again",
];

pub(super) fn offer(cockpit: &mut Cockpit, session: SessionId, cx: &mut Context<Cockpit>) {
    let payload = TracePayload::Tool {
        tool: OFFERS_A_RULE.to_owned(),
        input: json!({ "rule": RULE, "files": ["lib/split/**"], "said": SAID }),
        output: None,
        status: ToolStatus::Completed,
    };
    let kind = TraceKind::ToolCall;
    let event = TraceEvent::new(session, Stage::Direct, AGENT, kind, RULE);
    let event = event.with_payload(payload).finished();
    cockpit.receive(vec![BusRecv::Event(BusEvent::Trace(event.into()))], cx);
}
