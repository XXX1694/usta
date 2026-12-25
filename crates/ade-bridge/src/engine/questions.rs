use ade_core::{EventBus, Line, QuestionAnswer, TraceKind, TracePayload};
use ade_words::Told;
use serde_json::{Map, Value, json};

use super::Live;
use super::asks::{Answer, Ask, Question, answered, asked_as};
use super::verdict::decided_as;
use crate::agent::Agent;
use crate::describe::shorten;
use crate::visit::Visit;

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
        let texts = || asked.iter().map(|question| &question["question"]);
        let is_twofold = texts()
            .enumerate()
            .any(|(at, text)| texts().take(at).any(|it| it == text));
        let mut pickable = !asked.is_empty() && !is_twofold;
        let mut items = Vec::new();
        for (index, question) in asked.iter().enumerate() {
            let text = question
                .get("question")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let options = question.get("options").and_then(Value::as_array);
            let options = options.into_iter().flatten();
            let said = |option: &Value, name: &str| {
                let said = option.get(name).and_then(Value::as_str);
                said.map(|said| said.trim().to_owned())
            };
            let (labels, about): (Vec<String>, Vec<String>) = options
                .filter_map(|option| {
                    let label = option.get("label").and_then(Value::as_str)?;
                    let about = said(option, "description").unwrap_or_default();
                    Some((label.to_owned(), about))
                })
                .unzip();
            let is_explained = about.iter().any(|about| !about.is_empty());
            let about = if is_explained { about } else { Vec::new() };
            let many = question.get("multiSelect").and_then(Value::as_bool) == Some(true);
            pickable &= !many && !labels.is_empty() && !text.is_empty();
            let kind = format!("question-{index}");
            let (request_id, row) = visit.ask.card(self.session.id, &kind);
            let event = self
                .trace_by(&by, TraceKind::Question, shorten(&text, 160))
                .with_id(row)
                .with_payload(TracePayload::Question {
                    request_id,
                    question: text.clone(),
                    options: labels.clone(),
                    about,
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
            (true, Some(first)) => Line::from(first),
            (true, None) => Told::HasAQuestion.into(),
            (false, _) => Told::WaitsInTheTerminal.into(),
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
            self.session.asks_for(Told::WaitsInTheTerminal);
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
        let updated = json!({ "questions": tool_input["questions"], "answers": answers });
        if let Some(answer) = answer.take() {
            let decision = json!({ "behavior": "allow", "updatedInput": updated });
            let _ = answer.send(Some(decided_as(&decision)));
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
