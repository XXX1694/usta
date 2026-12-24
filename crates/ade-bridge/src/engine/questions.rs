use ade_core::{EventBus, QuestionAnswer, TraceKind, TracePayload};
use serde_json::{Map, Value, json};

use super::Live;
use super::asks::{Answer, Ask, Question, answered, asked_as};
use crate::agent::Agent;
use crate::describe::shorten;
use crate::visit::Visit;

pub(super) const QUESTION_IN_TERMINAL: &str = "Waiting in the terminal";

impl Live {
    pub(super) fn questions(
        &mut self,
        visit: Visit,
        by: Agent,
        tool_input: Value,
        answer: Answer,
        bus: &EventBus,
    ) {
        let asked = tool_input
            .get("questions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.starts_to_ask(&by, bus);
        let mut pickable = !asked.is_empty();
        let mut items = Vec::new();
        for (index, question) in asked.iter().enumerate() {
            let text = question
                .get("question")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let labels: Vec<String> = question
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|option| option.get("label").and_then(Value::as_str))
                .map(str::to_owned)
                .collect();
            let many = question.get("multiSelect").and_then(Value::as_bool) == Some(true);
            pickable &= !many && !labels.is_empty() && !text.is_empty();
            let request_id = format!("question-{}-{index}", visit.ask);
            let event = self
                .trace_by(&by, TraceKind::Question, shorten(&text, 160))
                .with_id(visit.ask.row_of(self.session.id, &request_id))
                .with_payload(TracePayload::Question {
                    request_id,
                    question: text.clone(),
                    options: labels.clone(),
                    answer: None,
                });
            items.push(Question {
                text,
                labels,
                event,
                chosen: None,
            });
        }
        if !pickable {
            items.iter_mut().for_each(hand_over);
        }
        for item in &items {
            bus.publish_trace(item.event.clone());
        }
        let answer = if pickable {
            Some(answer)
        } else {
            let _ = answer.send(None);
            None
        };
        let first = items.first().map(|item| item.text.clone());
        self.needs_you(match (pickable, first) {
            (true, Some(first)) => first,
            (true, None) => "Claude has a question".to_owned(),
            (false, _) => QUESTION_IN_TERMINAL.to_owned(),
        });
        self.asks.push(Ask::Questions {
            visit,
            by,
            tool_input,
            items,
            answer,
            in_terminal: !pickable,
        });
    }

    pub(super) fn question_reply(
        &mut self,
        request_id: &str,
        reply: QuestionAnswer,
        bus: &EventBus,
    ) {
        let Some(at) = self.asks.iter().position(|ask| {
            matches!(ask, Ask::Questions { items, .. }
                if items.iter().any(|item| asked_as(&item.event) == Some(request_id)))
        }) else {
            return;
        };
        let Ask::Questions {
            tool_input,
            items,
            answer,
            in_terminal,
            ..
        } = &mut self.asks[at]
        else {
            return;
        };
        if answer.as_ref().is_none_or(|answer| answer.is_closed()) {
            return;
        }
        if matches!(reply, QuestionAnswer::Skipped) {
            if let Some(answer) = answer.take() {
                let _ = answer.send(None);
            }
            *in_terminal = true;
            for item in items.iter_mut() {
                hand_over(item);
                bus.publish_trace(item.event.clone());
            }
            self.session.attention = Some(QUESTION_IN_TERMINAL.to_owned());
            return;
        }
        for item in items.iter_mut() {
            if asked_as(&item.event) == Some(request_id) {
                item.chosen = Some(reply);
                item.event = answered(&item.event, reply);
                bus.publish_trace(item.event.clone());
            }
        }
        if items.iter().any(|item| item.chosen.is_none()) {
            return;
        }
        let mut answers = Map::new();
        for item in items.iter() {
            if let Some(QuestionAnswer::Chosen { index }) = item.chosen
                && let Some(label) = item.labels.get(index)
            {
                answers.insert(item.text.clone(), Value::String(label.clone()));
            }
        }
        let mut updated = tool_input.clone();
        if let Some(fields) = updated.as_object_mut() {
            fields.insert("answers".to_owned(), Value::Object(answers));
        }
        if let Some(answer) = answer.take() {
            let _ = answer.send(Some(json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "allow",
                    "permissionDecisionReason": "Answered in Usta",
                    "updatedInput": updated,
                }
            })));
        }
        self.asks.remove(at);
        self.resume();
    }

    pub(super) fn questions_answered(&mut self, by: &Agent, response: &Value, bus: &EventBus) {
        let Some(at) = self
            .asks
            .iter()
            .position(|ask| matches!(ask, Ask::Questions { .. }) && ask.by() == by)
        else {
            return;
        };
        let Ask::Questions { items, answer, .. } = self.asks.remove(at) else {
            return;
        };
        if let Some(answer) = answer {
            let _ = answer.send(None);
        }
        let given = response.get("answers").and_then(Value::as_object);
        for item in items.into_iter().filter(|item| item.chosen.is_none()) {
            let label = given
                .and_then(|given| given.get(&item.text))
                .and_then(Value::as_str);
            let reply = label
                .and_then(|label| item.labels.iter().position(|known| known == label))
                .map_or(QuestionAnswer::Skipped, |index| QuestionAnswer::Chosen {
                    index,
                });
            let mut event = item.event;
            if let TracePayload::Question { options, .. } = &mut event.payload {
                options.clone_from(&item.labels);
            }
            bus.publish_trace(answered(&event, reply));
        }
        self.resume();
    }
}

pub(super) fn hand_over(item: &mut Question) {
    item.chosen = None;
    item.event.finished_at = None;
    if let TracePayload::Question {
        options, answer, ..
    } = &mut item.event.payload
    {
        options.clear();
        *answer = None;
    }
}
