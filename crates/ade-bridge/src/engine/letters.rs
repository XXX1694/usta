use ade_core::letter::{SEND_MESSAGE, addressee, agent_reached, line_of};
use ade_core::{Delivery, EventId, Line, TraceEvent, TraceKind, TracePayload};
use ade_words::{Told, Tongue, said_in};
use serde_json::Value;

use super::Live;
use crate::agent::Agent;
use crate::describe::shorten;

const LINE: usize = 160;

fn written<'a>(input: &'a Value, key: &str) -> &'a str {
    input.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub(super) fn is_letter(tool: &str) -> bool {
    tool == SEND_MESSAGE
}

impl Live {
    fn addressee(&self, input: &Value) -> (String, Option<EventId>) {
        let to = written(input, "to");
        let Some(id) = self.roster.found(to) else {
            return (to.to_owned(), None);
        };
        let (kind, launch) = self.crew.signature(id);
        let name = self.roster.name_of(id).unwrap_or(kind);
        (name.to_owned(), launch)
    }

    pub(super) fn writing(&self, tool: &str, input: &Value) -> Option<Line> {
        let (to, _) = is_letter(tool).then(|| self.addressee(input))?;
        let who = said_in(Tongue::English, || addressee(&to).to_owned());
        Some(Told::WritingTo { who }.into())
    }

    pub(super) fn letter(&self, by: &Agent, input: &Value) -> TraceEvent {
        let (to, member) = self.addressee(input);
        self.trace_by(by, TraceKind::Letter, shorten(line_of(input), LINE))
            .with_payload(TracePayload::Letter {
                to,
                member,
                text: written(input, "message").to_owned(),
                delivery: Delivery::Unknown,
            })
    }

    pub(super) fn letter_went(
        &mut self,
        row: &mut TraceEvent,
        input: &Value,
        call: Option<&str>,
        response: &Value,
    ) {
        let went = Delivery::of(response);
        if let Some(id) = agent_reached(response) {
            let pinned = response.get("pin").map(|pin| written(pin, "name"));
            self.roster.learn(id, pinned.unwrap_or_default());
            if went == Delivery::Woke {
                self.roster.begins(id, call);
                if !self.roster.round(id, call).has_handed_in() {
                    self.crew.woken(id);
                }
            }
        }
        let (name, launch) = self.addressee(input);
        if let TracePayload::Letter {
            to,
            member,
            delivery,
            ..
        } = &mut row.payload
        {
            *to = name;
            *member = launch.or(*member);
            *delivery = went;
        }
    }
}
