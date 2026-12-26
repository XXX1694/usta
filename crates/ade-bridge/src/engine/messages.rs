use std::collections::BTreeMap;

use ade_core::{EventBus, TraceEvent, TraceKind, TracePayload};

use super::Live;
use crate::agent::Agent;
use crate::describe::said_line;

const SUMMARY: usize = 120;

pub(super) struct Streaming {
    by: Agent,
    message_id: Option<String>,
    event: TraceEvent,
    parts: BTreeMap<u32, String>,
    whole: Option<String>,
    is_past: bool,
}

impl Streaming {
    fn new(message_id: Option<&str>, event: TraceEvent) -> Self {
        Self {
            by: Agent::Main,
            message_id: message_id.map(str::to_owned),
            event,
            parts: BTreeMap::new(),
            whole: None,
            is_past: false,
        }
    }

    fn take_piece(&mut self, index: u32, piece: String, last: bool, bus: &EventBus) {
        if self.whole.is_none() {
            self.parts.insert(index, piece);
            let finished = last || !self.event.is_running();
            self.publish(finished, bus);
        }
    }

    fn text(&self) -> String {
        match &self.whole {
            Some(whole) => whole.clone(),
            None => self.parts.values().map(String::as_str).collect(),
        }
    }

    fn is_part_of(&self, whole: &str) -> bool {
        let mut rest = whole;
        self.parts.iter().all(|(index, piece)| {
            let piece = piece.trim();
            let found = match index {
                0 => rest.starts_with(piece).then_some(0),
                _ => rest.find(piece),
            };
            if let Some(at) = found {
                rest = &rest[at + piece.len()..];
            }
            found.is_some()
        })
    }

    fn publish(&mut self, finished: bool, bus: &EventBus) {
        let text = self.text();
        let mut event = self
            .event
            .clone()
            .with_summary(said_line(&text, SUMMARY))
            .with_payload(TracePayload::Text { text });
        if finished {
            event.finish();
        }
        self.event = event.clone();
        bus.publish_trace(event);
    }
}

impl Live {
    pub(super) fn display(
        &mut self,
        message_id: &str,
        index: u32,
        last: bool,
        delta: String,
        bus: &EventBus,
    ) {
        self.streamed = true;
        if let Some(closed) = &mut self.closed
            && closed.message_id.as_deref() == Some(message_id)
        {
            closed.take_piece(index, delta, last, bus);
            return;
        }
        let adopted = self.message.as_mut().is_some_and(|message| {
            let known = message.message_id.as_deref() == Some(message_id);
            let from_stop = message.message_id.is_none()
                && message
                    .whole
                    .as_deref()
                    .is_some_and(|whole| whole.contains(delta.trim()));
            if from_stop {
                message.message_id = Some(message_id.to_owned());
            }
            known || from_stop
        });
        if !adopted {
            self.close_message(&Agent::Main, bus);
            let row = self.trace(TraceKind::Message, "");
            self.message = Some(Streaming::new(Some(message_id), row));
        }
        let Some(message) = self.message.as_mut() else {
            return;
        };
        if message.whole.is_some() {
            return;
        }
        message.take_piece(index, delta, last, bus);
        let line = said_line(&message.text(), SUMMARY);
        self.tell(line.into());
    }

    pub(super) fn close_message(&mut self, by: &Agent, bus: &EventBus) {
        if let Some(mut message) = self.message.take_if(|message| message.by == *by) {
            if message.event.is_running() {
                message.publish(true, bus);
            }
            self.closed = Some(message);
        }
    }

    pub(super) fn leaves_what_was_said_behind(&mut self) {
        if let Some(closed) = &mut self.closed {
            closed.is_past = true;
        }
    }

    fn was_the_last_to_say(&self, words: &str) -> bool {
        self.message.is_none()
            && self.closed.as_ref().is_some_and(|closed| {
                closed.by.is_main()
                    && closed.message_id.is_some()
                    && !closed.is_past
                    && closed.text().trim() == words
            })
    }

    pub(super) fn conclude(&mut self, last: Option<&str>, bus: &EventBus) {
        let Some(last) = last.map(str::trim).filter(|last| !last.is_empty()) else {
            self.close_message(&Agent::Main, bus);
            return;
        };
        let continues = self
            .message
            .as_ref()
            .is_some_and(|message| match &message.whole {
                Some(whole) => last.starts_with(whole.trim()),
                None => message.is_part_of(last),
            });
        let is_told = self.said_since_the_prompt
            && self.said.as_deref().is_some_and(|said| said.trim() == last);
        if !continues && (is_told || self.was_the_last_to_say(last)) {
            self.close_message(&Agent::Main, bus);
            self.said = Some(last.to_owned());
            return;
        }
        if !continues {
            self.close_message(&Agent::Main, bus);
            self.message = Some(Streaming::new(None, self.trace(TraceKind::Message, "")));
        }
        if let Some(message) = self.message.as_mut() {
            let changed = message.text().trim() != last || message.event.is_running();
            message.whole = Some(last.to_owned());
            if changed {
                message.publish(true, bus);
            }
        }
        self.said = Some(last.to_owned());
    }

    pub(super) fn say(&mut self, text: &str, bus: &EventBus) {
        if self.said.as_deref() == Some(text) {
            return;
        }
        self.close_message(&Agent::Main, bus);
        let mut message = Streaming::new(None, self.trace(TraceKind::Message, ""));
        message.whole = Some(text.to_owned());
        message.publish(true, bus);
        self.message = Some(message);
        self.said = Some(text.to_owned());
        self.said_since_the_prompt = true;
        self.tell(said_line(text, SUMMARY).into());
    }
}
