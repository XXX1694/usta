use ade_core::deeds::{self, Tense};
use ade_core::{
    EventBus, Fact, Line, PermissionDecision, QuestionAnswer, TraceEvent, TraceKind, TracePayload,
    UserReply,
};
use ade_words::Told;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::Live;
use super::running::{Outcome, settled};
use crate::agent::{Agent, Whose};
use crate::always;
use crate::asked::{PLAN_TOOL, QUESTION_TOOL, asked};
use crate::describe::{deed, detail, shorten, uncapitalized};
use crate::event::{HookEvent, HookKind};
use crate::server::Looked;
use crate::visit::Visit;

const DENIED: &str = "Denied in Usta";
const REPLACES: &str = "Replaces the existing file";

pub(super) const NOT_ALLOWED: &str = "Not allowed";

pub(super) type Answer = oneshot::Sender<Option<Value>>;

pub(super) enum Ask {
    Permission {
        visit: Visit,
        by: Agent,
        tool_name: String,
        tool_input: Value,
        suggestions: Vec<Value>,
        event: Box<TraceEvent>,
        answer: Option<Answer>,
        in_terminal: bool,
    },
    Questions {
        visit: Visit,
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

pub(super) fn in_brief(told: impl Into<Line>) -> Line {
    told.into().map(|text| shorten(text, 160))
}

impl Ask {
    pub(super) fn visit(&self) -> &Visit {
        match self {
            Ask::Permission { visit, .. } | Ask::Questions { visit, .. } => visit,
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
            about: Vec::new(),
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
    Some(decided_as(&decision))
}

pub(super) fn decided_as(decision: &Value) -> Value {
    json!({
        "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision }
    })
}

impl Live {
    pub(super) fn ask(
        &mut self,
        visit: Visit,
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
                ..
            } if tool_name == QUESTION_TOOL => {
                self.questions(visit, by, tool_input, answer, bus);
            }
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
                let wish = self.wish_for(&tool_name, &tool_input, looked.replaces);
                if tool_name == PLAN_TOOL {
                    asked.always = always::meaning(&[accepting_edits()]);
                } else {
                    asked = asked.wishing(wish.clone());
                    asked.always = always::meaning(&permission_suggestions);
                    asked.lasting = always::brief(&permission_suggestions);
                }
                self.starts_to_ask(&by, bus);
                let (summary, attention) = if tool_name == PLAN_TOOL {
                    (Told::PlanReady, Fact::from(Told::PlanReady))
                } else if let Some(act) = deed(&tool_name, Tense::Asked, &tool_input, None) {
                    let act = uncapitalized(&act);
                    (
                        Told::UstaAsksTo { act: act.clone() },
                        Told::AllowUstaTo { act }.into(),
                    )
                } else {
                    let (tool, what) = (tool.clone(), what.clone());
                    (Told::AsksToUse { tool, what }, Fact::Wants(wish))
                };
                let (request_id, row) = visit.ask.card(self.session.id, "permission");
                let event = self
                    .trace_by(&by, TraceKind::Permission, in_brief(summary))
                    .with_id(row)
                    .with_payload(TracePayload::Permission {
                        request_id,
                        tool: tool.clone(),
                        detail: what.clone(),
                        asked: Some(asked),
                        decision: None,
                    });
                bus.publish_trace(event.clone());
                self.needs_you(in_brief(attention));
                self.asks.push(Ask::Permission {
                    visit,
                    by,
                    tool_name,
                    tool_input,
                    suggestions: permission_suggestions,
                    event: Box::new(event),
                    answer: Some(answer),
                    in_terminal: false,
                });
            }
            HookKind::PreToolUse(call) => {
                if looked.is_refused {
                    self.refused(&by, &call, bus);
                    self.a_step_is_over(&by);
                }
                if !answer.is_closed() {
                    let _ = answer.send(self.fact_for(&by));
                }
            }
            HookKind::SubagentStart => {
                let _ = answer.send(self.brief_for_a_subagent(&by));
            }
            _ => {
                let _ = answer.send(None);
            }
        }
    }

    pub(super) fn starts_to_ask(&mut self, by: &Agent, bus: &EventBus) {
        self.wake();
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
            UserReply::HasTextOf { strangers, .. } => self.meets(strangers),
            UserReply::TrustsTheText { .. } => self.trusts_the_text(),
            UserReply::AsksInTerminal { .. } => self.was_seen_to_ask(),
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
