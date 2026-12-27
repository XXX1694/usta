use ade_core::{EventBus, Line, Picks, QuestionAnswer, Settled, TraceKind, TracePayload};
use ade_words::Told;
use serde_json::{Map, Value, json};

use super::Live;
use super::answers::answered;
use super::asks::{Answer, Ask, Question, asked_as};
use super::verdict::decided_as;
use crate::agent::Agent;
use crate::describe::shorten;
use crate::visit::Visit;

const BETWEEN_ANSWERS: &str = ", ";

impl Live {
    pub(super) fn questions(
        &mut self,
        visit: Visit,
        by: Agent,
        tool_input: Value,
        answer: Option<Answer>,
        bus: &EventBus,
    ) {
        let is_shown = answer.is_none();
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
            let fits = !many || labels.len() <= Picks::MOST;
            pickable &= fits && !labels.is_empty() && !text.is_empty();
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
                    many,
                    answer: None,
                    settled: is_shown.then_some(Settled::Elsewhere),
                });
            items.push(Question {
                text,
                labels,
                many,
                event,
                chosen: None,
            });
        }
        if !pickable && !is_shown {
            items.iter_mut().for_each(hand_over);
        }
        for item in &items {
            bus.publish_trace(item.event.clone());
        }
        let answer = match answer {
            Some(answer) if !pickable => {
                let _ = answer.send(None);
                None
            }
            other => other,
        };
        let first = items.first().map(|item| item.text.clone());
        let first = first.filter(|text| !text.is_empty());
        self.needs_you(match (pickable || is_shown, first) {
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
            in_terminal: is_shown || !pickable,
        });
    }

    pub(super) fn question_reply(
        &mut self,
        request_id: &str,
        reply: QuestionAnswer,
        bus: &EventBus,
    ) {
        let how = self.is_answered_as();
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
            if asked_as(&item.event) == Some(request_id)
                && let Some(reply) = item.taken(reply)
            {
                item.chosen = Some(reply);
                item.event = answered(&item.event, reply, Some(how));
                bus.publish_trace(item.event.clone());
            }
        }
        if items.iter().any(|item| item.chosen.is_none()) {
            return;
        }
        let mut answers = Map::new();
        for item in items.iter() {
            if let Some(said) = item.said() {
                answers.insert(item.text.clone(), Value::String(said));
            }
        }
        let updated = json!({ "questions": tool_input["questions"], "answers": answers });
        let decision = json!({ "behavior": "allow", "updatedInput": updated });
        let sends = |answer: Answer| answer.send(Some(decided_as(&decision))).is_ok();
        if !answer.take().is_some_and(sends) {
            for item in items.iter_mut().filter(|_| how != Settled::Sent) {
                let reply = item.chosen.unwrap_or(QuestionAnswer::Skipped);
                item.event = answered(&item.event, reply, Some(Settled::Sent));
                bus.publish_trace(item.event.clone());
            }
        }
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
        for item in items {
            if given.is_none() && item.chosen.is_some() {
                continue;
            }
            let label = given
                .and_then(|given| given.get(&item.text))
                .and_then(Value::as_str);
            let reply = label.and_then(|label| item.heard(label));
            let reply = reply.unwrap_or(QuestionAnswer::Skipped);
            let how = match item.chosen == Some(reply) {
                true => Settled::Here,
                false => Settled::Elsewhere,
            };
            let mut event = item.event;
            if item.chosen == Some(reply) && event.settled_by() == Some(how) {
                continue;
            }
            if let TracePayload::Question { options, .. } = &mut event.payload {
                options.clone_from(&item.labels);
            }
            bus.publish_trace(answered(&event, reply, Some(how)));
        }
        self.resume();
    }
}

pub(super) fn hand_over(item: &mut Question) {
    item.chosen = None;
    item.event.finished_at = None;
    if let TracePayload::Question {
        options,
        answer,
        settled,
        ..
    } = &mut item.event.payload
    {
        options.clear();
        (*answer, *settled) = (None, None);
    }
}

impl Question {
    fn taken(&self, reply: QuestionAnswer) -> Option<QuestionAnswer> {
        match (reply, self.many) {
            (QuestionAnswer::Chosen { index }, true) => Some(QuestionAnswer::Several {
                picks: Picks::from_iter([index]),
            }),
            (QuestionAnswer::Several { picks }, true) => {
                let is_known = !picks.is_empty() && picks.named(&self.labels).is_some();
                is_known.then_some(reply)
            }
            (QuestionAnswer::Several { .. }, false) => None,
            (QuestionAnswer::Chosen { .. } | QuestionAnswer::Skipped, _) => Some(reply),
        }
    }

    fn said(&self) -> Option<String> {
        match self.chosen? {
            QuestionAnswer::Chosen { index } => self.labels.get(index).cloned(),
            QuestionAnswer::Several { picks } => {
                let named = picks.named(&self.labels)?;
                Some(named.join(BETWEEN_ANSWERS))
            }
            QuestionAnswer::Skipped => None,
        }
    }

    fn heard(&self, said: &str) -> Option<QuestionAnswer> {
        if self.many {
            return several(&self.labels, said).map(|picks| QuestionAnswer::Several { picks });
        }
        let index = self.labels.iter().position(|known| known == said)?;
        Some(QuestionAnswer::Chosen { index })
    }
}

fn several(labels: &[String], said: &str) -> Option<Picks> {
    let mut picks = Picks::default();
    let mut rest = said.trim();
    while !rest.is_empty() {
        let ends_an_answer = |after: &str| after.is_empty() || after.starts_with(',');
        let begins = |label: &str| rest.strip_prefix(label).is_some_and(ends_an_answer);
        let index = (0..labels.len())
            .filter(|&index| begins(&labels[index]))
            .max_by_key(|&index| labels[index].len())?;
        if !picks.has(index) {
            picks = picks.toggled(index);
        }
        let after = &rest[labels[index].len()..];
        rest = after.trim_start_matches(',').trim_start();
    }
    (!picks.is_empty()).then_some(picks)
}
