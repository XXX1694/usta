use std::collections::BTreeMap;

use ade_core::{EventBus, TraceEvent, TraceKind, TracePayload};

use super::Live;
use crate::describe::first_line;

const SUMMARY: usize = 120;

pub(super) struct Streaming {
    message_id: Option<String>,
    event: TraceEvent,
    parts: BTreeMap<u32, String>,
    whole: Option<String>,
}

impl Streaming {
    fn text(&self) -> String {
        match &self.whole {
            Some(whole) => whole.clone(),
            None => self.parts.values().map(String::as_str).collect(),
        }
    }

    fn publish(&mut self, finished: bool, bus: &EventBus) {
        let text = self.text();
        let mut event = self
            .event
            .clone()
            .with_summary(first_line(&text, SUMMARY))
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
            self.close_message(bus);
            self.message = Some(Streaming {
                message_id: Some(message_id.to_owned()),
                event: self.trace(TraceKind::Message, ""),
                parts: BTreeMap::new(),
                whole: None,
            });
        }
        let Some(message) = self.message.as_mut() else {
            return;
        };
        if message.whole.is_some() {
            return;
        }
        message.parts.insert(index, delta);
        let finished = last || !message.event.is_running();
        message.publish(finished, bus);
        self.session.activity = Some(first_line(
            &self
                .message
                .as_ref()
                .map(Streaming::text)
                .unwrap_or_default(),
            SUMMARY,
        ));
    }

    pub(super) fn close_message(&mut self, bus: &EventBus) {
        if let Some(mut message) = self.message.take()
            && message.event.is_running()
        {
            message.publish(true, bus);
        }
    }

    pub(super) fn conclude(&mut self, last: Option<&str>, bus: &EventBus) {
        let Some(last) = last.map(str::trim).filter(|last| !last.is_empty()) else {
            self.close_message(bus);
            return;
        };
        let continues = self
            .message
            .as_ref()
            .is_some_and(|message| last.starts_with(message.text().trim()));
        if !continues {
            self.close_message(bus);
            self.message = Some(Streaming {
                message_id: None,
                event: self.trace(TraceKind::Message, ""),
                parts: BTreeMap::new(),
                whole: None,
            });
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
        self.close_message(bus);
        let mut message = Streaming {
            message_id: None,
            event: self.trace(TraceKind::Message, ""),
            parts: BTreeMap::new(),
            whole: Some(text.to_owned()),
        };
        message.publish(true, bus);
        self.message = Some(message);
        self.said = Some(text.to_owned());
        self.session.activity = Some(first_line(text, SUMMARY));
    }
}
