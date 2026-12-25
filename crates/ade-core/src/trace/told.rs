use ade_words::Told;

use super::{TraceEvent, TraceKind};
use crate::fact::{self, Line, Memory};

impl TraceEvent {
    pub fn says(&mut self, summary: impl Into<Line>) {
        let Line { text, fact } = summary.into();
        self.summary = text;
        self.fact = fact;
    }

    pub fn said(&self) -> String {
        fact::said(&self.summary, self.fact.as_ref(), self.memory())
    }

    pub fn is_about(&self, told: &Told) -> bool {
        let fact = fact::fact_of(&self.summary, self.fact.as_ref(), Memory::WholeSentences);
        fact.is_some_and(|fact| fact.is(told))
    }

    fn memory(&self) -> Memory {
        match self.kind {
            TraceKind::Permission | TraceKind::GateCheck | TraceKind::Error => Memory::AnySentence,
            TraceKind::Prompt
            | TraceKind::Message
            | TraceKind::Thought
            | TraceKind::Question
            | TraceKind::Letter => Memory::Nothing,
            _ => Memory::WholeSentences,
        }
    }
}
