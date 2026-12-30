use ade_core::deeds::{self, Tense};
use ade_core::{
    Ability, EventBus, Fact, Line, PermissionDecision, Picks, QuestionAnswer, Settled, TraceEvent,
    TraceKind, TracePayload,
};
use ade_words::Told;
use serde_json::Value;
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::Live;
use super::verdict::accepting_edits;
use crate::agent::Agent;
use crate::always;
use crate::asked::{PLAN_TOOL, QUESTION_TOOL, asked};
use crate::describe::{deed, detail, shorten, uncapitalized};
use crate::event::{HookEvent, HookKind};
use crate::server::Looked;
use crate::visit::Visit;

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
        said: Option<PermissionDecision>,
        said_at: Option<Instant>,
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
    pub(super) many: bool,
    pub(super) event: TraceEvent,
    pub(super) chosen: Option<Chose>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Chose {
    One(usize),
    Several(Picks),
    Skipped,
}

impl From<QuestionAnswer> for Chose {
    fn from(answer: QuestionAnswer) -> Self {
        match answer {
            QuestionAnswer::Chosen { index } => Chose::One(index),
            QuestionAnswer::Skipped => Chose::Skipped,
        }
    }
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

fn held_unless(is_shown: bool, answer: Answer) -> Option<Answer> {
    match is_shown {
        true => {
            let _ = answer.send(None);
            None
        }
        false => Some(answer),
    }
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
        let has_a_phone =
            event.common.phone.is_some() && self.session.can(Ability::LivesOnThePhone);
        let is_shown = looked.may_be_shown && has_a_phone;
        match event.kind {
            HookKind::PermissionRequest {
                tool_name,
                tool_input,
                ..
            } if looked.is_refused => {
                self.tools.end_refused(&by, &tool_name, &tool_input, bus);
                self.a_step_is_over(&by);
            }
            HookKind::PermissionRequest {
                tool_name,
                tool_input,
                ..
            } if tool_name == QUESTION_TOOL => {
                let held = held_unless(is_shown, answer);
                self.questions(visit, by, tool_input, held, bus);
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
                let wish = match &looked.private {
                    Some(file) => wish.taking(file),
                    None => wish,
                };
                if tool_name == PLAN_TOOL {
                    asked.always = always::meaning(&[accepting_edits()]);
                } else {
                    asked = asked.wishing(wish.clone());
                    asked.always = always::meaning(&permission_suggestions);
                    asked.lasting = always::brief(&permission_suggestions);
                }
                asked.in_terminal = is_shown;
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
                        settled: is_shown.then_some(Settled::Elsewhere),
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
                    answer: held_unless(is_shown, answer),
                    in_terminal: is_shown,
                    said: None,
                    said_at: None,
                });
            }
            HookKind::PreToolUse(call) => {
                if looked.is_refused {
                    self.refused(&by, &call, bus);
                    self.a_step_is_over(&by);
                } else {
                    self.is_let_through(&by);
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
        self.forgets_what_was_answered(by);
        match by {
            Agent::Main => self.open_turn(),
            Agent::Sub(id) => self.crew.works(id),
        }
        self.close_message(by, bus);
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
