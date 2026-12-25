use ade_core::{EventBus, TraceKind, TracePayload};
use ade_words::Told;

use super::Live;
use crate::agent::Agent;
use crate::describe::said_line;

const SUMMARY: usize = 120;

impl Live {
    pub(super) fn thinks(&mut self, thought: &str, text: &str, bus: &EventBus) {
        self.close_message(&Agent::Main, bus);
        let known = self.thought.take().filter(|(known, _)| known == thought);
        let row = known.map_or_else(|| self.trace(TraceKind::Thought, ""), |(_, row)| row);
        let row = row.with_summary(said_line(text, SUMMARY));
        let row = row.with_payload(TracePayload::Text {
            text: text.to_owned(),
        });
        self.thought = Some((thought.to_owned(), row.clone()));
        bus.publish_trace(row.finished());
        self.busy(&Agent::Main, Told::Thinking);
    }
}
