use ade_core::deeds::{self, Tense};
use ade_core::{
    EventBus, PermissionDecision, QuestionAnswer, TraceEvent, TraceKind, TracePayload, UserReply,
};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::Live;
use super::running::{Outcome, settled};
use crate::agent::{Agent, Whose};
use crate::asked::{PLAN_TOOL, asked};
use crate::describe::{PLAN_READY, deed, detail, shorten, uncapitalized};
use crate::event::{HookEvent, HookKind, ToolCall};
use crate::server::Looked;
use crate::{always, orchestrator_guard, window_guard};

const DENIED: &str = "Denied in Usta";
const REPLACES: &str = "Replaces the existing file";

pub(super) const NOT_ALLOWED: &str = "Not allowed";
pub(super) const NEEDS_THE_TERMINAL: &str = "Waiting in the terminal";

pub(super) type Answer = oneshot::Sender<Option<Value>>;

pub(super) enum Ask {
    Permission {
        ask: u64,
        by: Agent,
        tool_name: String,
        tool_input: Value,
        suggestions: Vec<Value>,
        event: Box<TraceEvent>,
        answer: Option<Answer>,
        in_terminal: bool,
    },
    Questions {
        ask: u64,
        by: Agent,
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
    pub(super) fn id(&self) -> u64 {
        match self {
            Ask::Permission { ask, .. } | Ask::Questions { ask, .. } => *ask,
        }
    }

    pub(super) fn by(&self) -> &Agent {
        match self {
            Ask::Permission { by, .. } | Ask::Questions { by, .. } => by,
        }
    }

    pub(super) fn let_go(&mut self) {
        match self {
            Ask::Permission { answer, .. } | Ask::Questions { answer, .. } => {
                if let Some(answer) = answer.take() {
                    let _ = answer.send(None);
                }
            }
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

pub(super) fn decided(event: &TraceEvent, decision: PermissionDecision) -> TraceEvent {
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

fn accepting_edits() -> Value {
    json!({ "type": "setMode", "mode": "acceptEdits", "destination": "session" })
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
            "updatedPermissions": [accepting_edits()],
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
    pub(super) fn ask(
        &mut self,
        ask: u64,
        event: HookEvent,
        looked: Looked,
        answer: Answer,
        bus: &EventBus,
    ) {
        self.absorb(&event.common);
        let by = Agent::of(&event.common);
        match event.kind {
            HookKind::PermissionRequest {
                tool_name,
                tool_input,
                permission_suggestions,
            } => {
                let tool = deeds::label(&tool_name);
                let what = detail(&tool_name, &tool_input);
                let mut asked = asked(
                    &tool_name,
                    &tool_input,
                    looked.is_password,
                    looked.plan.as_deref(),
                );
                if looked.replaces {
                    asked = asked.noting(REPLACES);
                }
                asked.always = if tool_name == PLAN_TOOL {
                    always::meaning(&[accepting_edits()])
                } else {
                    always::meaning(&permission_suggestions)
                };
                if tool_name != PLAN_TOOL {
                    asked.lasting = always::brief(&permission_suggestions);
                }
                self.starts_to_ask(&by, bus);
                let (summary, attention) = if tool_name == PLAN_TOOL {
                    (PLAN_READY.to_owned(), PLAN_READY.to_owned())
                } else if let Some(act) = deed(&tool_name, Tense::Asked, &tool_input, None) {
                    let act = uncapitalized(&act);
                    (
                        format!("Usta asks to {act}"),
                        format!("Allow Usta to {act}"),
                    )
                } else {
                    (
                        format!("{tool} asks to use {what}"),
                        format!("Allow {tool}: {what}"),
                    )
                };
                let event = self
                    .trace_by(&by, TraceKind::Permission, shorten(&summary, 160))
                    .with_payload(TracePayload::Permission {
                        request_id: format!("permission-{ask}"),
                        tool: tool.clone(),
                        detail: what.clone(),
                        asked: Some(asked),
                        decision: None,
                    });
                bus.publish_trace(event.clone());
                self.needs_you(shorten(&attention, 160));
                self.asks.push(Ask::Permission {
                    ask,
                    by,
                    tool_name,
                    tool_input,
                    suggestions: permission_suggestions,
                    event: Box::new(event),
                    answer: Some(answer),
                    in_terminal: false,
                });
            }
            HookKind::PreToolUse(call) if call.tool_name == "AskUserQuestion" => {
                self.questions(ask, by, call.tool_input, answer, bus);
            }
            HookKind::PreToolUse(call) => {
                let refusal = self.refusal(&call, &by);
                if refusal.is_some() {
                    self.refused(&by, &call, bus);
                }
                let _ = answer.send(refusal.or_else(|| self.fact_for(&by)));
            }
            HookKind::SubagentStart => {
                let _ = answer.send(self.brief_for_a_subagent(&by));
            }
            _ => {
                let _ = answer.send(None);
            }
        }
    }

    fn refusal(&self, call: &ToolCall, by: &Agent) -> Option<Value> {
        window_guard::verdict(&call.tool_name, &call.tool_input).or_else(|| {
            let hands_over = self.session.orchestrates && !self.session.team_by_size;
            (hands_over && *by == Agent::Main)
                .then(|| orchestrator_guard::verdict(&call.tool_name, &call.tool_input))
                .flatten()
        })
    }

    pub(super) fn starts_to_ask(&mut self, by: &Agent, bus: &EventBus) {
        match by {
            Agent::Main => self.open_turn(),
            Agent::Sub(id) => self.crew.works(id),
        }
        self.close_message(by, bus);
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
                    matches!(ask, Ask::Permission { event, answer: Some(answer), .. }
                        if asked_as(event) == Some(request_id.as_str()) && !answer.is_closed())
                });
                let Some(Ask::Permission {
                    by,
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
                    let plan = (tool_name == PLAN_TOOL).then(|| tool_input.clone());
                    let _ = answer.send(permission_answer(
                        *decision,
                        reason.as_deref(),
                        &suggestions,
                        plan,
                    ));
                }
                bus.publish_trace(decided(&event, *decision));
                if *decision == PermissionDecision::Deny
                    && let Some(row) = self.tools.end_same(&by, &tool_name, &tool_input)
                {
                    let refused = Outcome::Failed(NOT_ALLOWED.to_owned());
                    bus.publish_trace(settled(row, refused));
                }
                self.resume();
            }
            UserReply::Question {
                request_id, answer, ..
            } => self.question_reply(request_id, *answer, bus),
            UserReply::PermissionMode { mode, .. } => self.ask_mode(*mode),
            UserReply::AnsweredInTerminal { .. } => self.answered_in_the_terminal(),
        }
    }

    pub(super) fn permission_settled(
        &mut self,
        by: &Agent,
        tool: &str,
        input: &Value,
        decision: PermissionDecision,
        bus: &EventBus,
    ) {
        let found = self.asks.iter().position(|ask| {
            matches!(ask, Ask::Permission { by: asker, tool_name, tool_input, .. }
                if asker == by
                    && tool_name == tool
                    && (tool_input == input || tool == PLAN_TOOL))
        });
        if let Some(Ask::Permission { event, answer, .. }) = found.map(|at| self.asks.remove(at)) {
            if let Some(answer) = answer {
                let _ = answer.send(None);
            }
            bus.publish_trace(decided(&event, decision));
            self.resume();
        }
    }

    pub(super) fn cancel_asks(
        &mut self,
        whose: Whose<'_>,
        decision: PermissionDecision,
        bus: &EventBus,
    ) {
        let (gone, kept): (Vec<Ask>, Vec<Ask>) = std::mem::take(&mut self.asks)
            .into_iter()
            .partition(|ask| whose.covers(ask.by()));
        self.asks = kept;
        for mut ask in gone {
            ask.let_go();
            match ask {
                Ask::Permission { event, .. } => {
                    if event.is_running() {
                        bus.publish_trace(decided(&event, decision));
                    }
                }
                Ask::Questions { items, .. } => {
                    for item in items.into_iter().filter(|item| item.chosen.is_none()) {
                        bus.publish_trace(answered(&item.event, QuestionAnswer::Skipped));
                    }
                }
            }
        }
    }
}

impl Ask {
    pub(super) fn is_waiting(&self) -> bool {
        match self {
            Ask::Permission {
                answer,
                in_terminal,
                ..
            }
            | Ask::Questions {
                answer,
                in_terminal,
                ..
            } => answer.is_some() || *in_terminal,
        }
    }
}
