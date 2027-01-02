use ade_words::Told;

use super::{TraceEvent, TraceKind};
use crate::deeds::{self, Tense};
use crate::fact::{self, Fact, Line, Memory};
use crate::timeline::tense_of;

impl TraceEvent {
    pub fn says(&mut self, summary: impl Into<Line>) {
        let Line { text, fact } = summary.into();
        self.summary = text;
        self.fact = fact;
    }

    pub fn said(&self) -> String {
        self.deed_in(tense_of(self))
            .unwrap_or_else(|| fact::said(&self.summary, self.fact.as_ref(), self.memory()))
    }

    pub fn deed_in(&self, tense: Tense) -> Option<String> {
        match &self.fact {
            Some(Fact::Deed { tool, named }) if self.is_what_was_written() => {
                Some(deeds::say_named(tool, tense, named.as_ref()))
            }
            _ => None,
        }
    }

    fn is_what_was_written(&self) -> bool {
        self.fact
            .as_ref()
            .is_some_and(|fact| fact.is_told_by(&self.summary))
    }

    pub fn is_about(&self, told: &Told) -> bool {
        let fact = fact::fact_of(&self.summary, self.fact.as_ref(), Memory::WholeSentences);
        fact.is_some_and(|fact| fact.is(told))
    }

    fn memory(&self) -> Memory {
        match self.kind {
            TraceKind::Permission | TraceKind::GateCheck => Memory::AnySentence,
            TraceKind::Prompt
            | TraceKind::Message
            | TraceKind::Thought
            | TraceKind::Question
            | TraceKind::Letter => Memory::Nothing,
            _ => Memory::WholeSentences,
        }
    }
}
