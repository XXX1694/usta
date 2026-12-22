use ade_core::{
    EventBus, PermissionDecision, QuestionAnswer, TraceEvent, TraceKind, TracePayload, UserReply,
};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::Live;
use crate::asked::{PLAN_TOOL, asked};
use crate::describe::{PLAN_READY, detail, shorten, tool_label};
use crate::event::{HookEvent, HookKind, ToolCall};
use crate::{orchestrator_guard, window_guard};

const DENIED: &str = "Denied in Usta";

pub(super) type Answer = oneshot::Sender<Option<Value>>;

pub(super) enum Ask {
    Permission {
        ask: u64,
        tool_name: String,
        tool_input: Value,
        suggestions: Vec<Value>,
        event: Box<TraceEvent>,
        answer: Option<Answer>,
    },
    Questions {
        ask: u64,
        tool_input: Value,
        items: Vec<Question>,
        answer: Option<Answer>,
        in_terminal: bool,
    },
}

pub(super) struct Question {
    pub(super) text: String,
    pub(super) labels: Vec<String>,
    pub(super) event: TraceEvent,
    pub(super) chosen: Option<QuestionAnswer>,
}

impl Ask {
    fn id(&self) -> u64 {
        match self {
            Ask::Permission { ask, .. } | Ask::Questions { ask, .. } => *ask,
        }
    }
}

pub(super) fn asked_as(event: &TraceEvent) -> Option<&str> {
    match &event.payload {
        TracePayload::Permission { request_id, .. } | TracePayload::Question { request_id, .. } => {
            Some(request_id)
        }
        _ => None,
    }
}

fn decided(event: &TraceEvent, decision: PermissionDecision) -> TraceEvent {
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
        },
        other => other,
    };
    event.clone().with_payload(payload).finished()
}

pub(super) fn answered(event: &TraceEvent, answer: QuestionAnswer) -> TraceEvent {
    let payload = match event.payload.clone() {
        TracePayload::Question {
            request_id,
            question,
            options,
            ..
        } => TracePayload::Question {
            request_id,
            question,
            options,
            answer: Some(answer),
        },
        other => other,
    };
    event.clone().with_payload(payload).finished()
}

fn permission_answer(
    decision: PermissionDecision,
    reason: Option<&str>,
    suggestions: &[Value],
    plan: Option<Value>,
) -> Option<Value> {
    let mut decision = match decision {
        PermissionDecision::AllowOnce => json!({ "behavior": "allow" }),
        PermissionDecision::AllowAlways if suggestions.is_empty() => json!({ "behavior": "allow" }),
        PermissionDecision::AllowAlways => {
            json!({ "behavior": "allow", "updatedPermissions": suggestions })
        }
        PermissionDecision::AllowAcceptingEdits => json!({
            "behavior": "allow",
            "updatedPermissions": [
                { "type": "setMode", "mode": "acceptEdits", "destination": "session" }
            ],
        }),
        PermissionDecision::Deny => {
            let message = reason
                .map(str::trim)
                .filter(|reason| !reason.is_empty())
                .unwrap_or(DENIED);
            json!({ "behavior": "deny", "message": message })
        }
        PermissionDecision::Cancelled => return None,
    };
    if let Some(plan) = plan.filter(|_| decision["behavior"] == "allow") {
        decision["updatedInput"] = plan;
    }
    Some(json!({
        "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision }
    }))
}

impl Live {
    pub(super) fn ask(&mut self, ask: u64, event: HookEvent, answer: Answer, bus: &EventBus) {
        self.absorb(&event.common);
        match event.kind {
            HookKind::PermissionRequest {
                tool_name,
                tool_input,
                permission_suggestions,
            } => {
                let tool = tool_label(&tool_name);
                let what = detail(&tool_name, &tool_input);
                let (summary, attention) = if tool_name == PLAN_TOOL {
                    (PLAN_READY.to_owned(), PLAN_READY.to_owned())
                } else {
                    (
                        format!("{tool} asks to use {what}"),
                        format!("Allow {tool}: {what}"),
                    )
                };
                let event = self
                    .trace(TraceKind::Permission, shorten(&summary, 160))
                    .with_payload(TracePayload::Permission {
                        request_id: format!("permission-{ask}"),
                        tool: tool.clone(),
                        detail: what.clone(),
                        asked: Some(asked(&tool_name, &tool_input)),
                        decision: None,
                    });
                self.close_message(bus);
                bus.publish_trace(event.clone());
                self.needs_you(shorten(&attention, 160));
                self.asks.push(Ask::Permission {
                    ask,
                    tool_name,
                    tool_input,
                    suggestions: permission_suggestions,
                    event: Box::new(event),
                    answer: Some(answer),
                });
            }
            HookKind::PreToolUse(call) if call.tool_name == "AskUserQuestion" => {
                self.questions(ask, call.tool_input, answer, bus);
            }
            HookKind::PreToolUse(call) => {
                let of_main_agent = event.common.agent_id.is_none();
                let refusal = self.refusal(&call, of_main_agent);
                if refusal.is_some() {
                    self.refused(&call, bus);
                }
                let _ = answer.send(refusal);
            }
            _ => {
                let _ = answer.send(None);
            }
        }
    }

    fn refusal(&self, call: &ToolCall, of_main_agent: bool) -> Option<Value> {
        window_guard::verdict(&call.tool_name, &call.tool_input).or_else(|| {
            (self.session.orchestrates && of_main_agent)
                .then(|| orchestrator_guard::verdict(&call.tool_name, &call.tool_input))
                .flatten()
        })
    }

    pub(super) fn reply(&mut self, reply: &UserReply, bus: &EventBus) {
        match reply {
            UserReply::Permission {
                request_id,
                decision,
                reason,
                ..
            } => {
                let found = self.asks.iter().position(|ask| {
                    matches!(ask, Ask::Permission { event, .. } if asked_as(event) == Some(request_id.as_str()))
                });
                let Some(Ask::Permission {
                    tool_name,
                    tool_input,
                    suggestions,
                    event,
                    answer,
                    ..
                }) = found.map(|at| self.asks.remove(at))
                else {
                    return;
                };
                if let Some(answer) = answer {
                    let plan = (tool_name == PLAN_TOOL).then_some(tool_input);
                    let _ = answer.send(permission_answer(
                        *decision,
                        reason.as_deref(),
                        &suggestions,
                        plan,
                    ));
                }
                bus.publish_trace(decided(&event, *decision));
                self.resume();
            }
            UserReply::Question {
                request_id, answer, ..
            } => self.question_reply(request_id, *answer, bus),
            UserReply::PermissionMode { mode, .. } => self.ask_mode(*mode),
        }
    }

    pub(super) fn abandon(&mut self, ask: u64, bus: &EventBus) {
        for pending in &mut self.asks {
            if pending.id() != ask {
                continue;
            }
            match pending {
                Ask::Permission { event, answer, .. } => {
                    if answer.take().is_some() {
                        **event = decided(event, PermissionDecision::Cancelled);
                        bus.publish_trace(TraceEvent::clone(event));
                    }
                }
                Ask::Questions {
                    answer,
                    in_terminal,
                    ..
                } => {
                    answer.take();
                    *in_terminal = false;
                }
            }
        }
        self.resume();
    }

    pub(super) fn permission_settled(
        &mut self,
        tool: &str,
        input: &Value,
        decision: PermissionDecision,
        bus: &EventBus,
    ) {
        let found = self.asks.iter().position(|ask| {
            matches!(ask, Ask::Permission { tool_name, tool_input, .. }
                if tool_name == tool && (tool_input == input || tool == PLAN_TOOL))
        });
        if let Some(Ask::Permission { event, answer, .. }) = found.map(|at| self.asks.remove(at)) {
            if let Some(answer) = answer {
                let _ = answer.send(None);
            }
            bus.publish_trace(decided(&event, decision));
            self.resume();
        }
    }

    pub(super) fn cancel_asks(&mut self, decision: PermissionDecision, bus: &EventBus) {
        for ask in std::mem::take(&mut self.asks) {
            match ask {
                Ask::Permission { event, answer, .. } => {
                    if let Some(answer) = answer {
                        let _ = answer.send(None);
                    }
                    if event.is_running() {
                        bus.publish_trace(decided(&event, decision));
                    }
                }
                Ask::Questions { items, answer, .. } => {
                    if let Some(answer) = answer {
                        let _ = answer.send(None);
                    }
                    for item in items.into_iter().filter(|item| item.chosen.is_none()) {
                        bus.publish_trace(answered(&item.event, QuestionAnswer::Skipped));
                    }
                }
            }
        }
    }

    pub(super) fn resume(&mut self) {
        if self.asks.iter().any(Ask::is_waiting) {
            return;
        }
        if self.session.agent_status == ade_core::AgentStatus::NeedsYou {
            self.working("Working");
        }
    }
}

impl Ask {
    pub(super) fn is_waiting(&self) -> bool {
        match self {
            Ask::Permission { answer, .. } => answer.is_some(),
            Ask::Questions {
                answer,
                in_terminal,
                ..
            } => answer.is_some() || *in_terminal,
        }
    }
}
