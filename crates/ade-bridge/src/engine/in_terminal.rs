use ade_words::Told;

use super::Live;
use super::asks::Ask;
use crate::agent::{Agent, Whose};
use crate::describe::{is_subagent, shorten};
use crate::event::ToolCall;

const SUMMARY: usize = 120;

#[derive(Default)]
pub(super) struct InTerminal {
    open: Vec<(Agent, String)>,
    about: Option<Vec<String>>,
}

impl InTerminal {
    fn asks(&mut self) {
        self.about = Some(self.open.iter().map(|(_, id)| id.clone()).collect());
    }

    fn end(&mut self, is_over: impl Fn(&Agent, &str) -> bool) -> Vec<String> {
        self.open
            .extract_if(.., |(by, id)| is_over(by, id))
            .map(|(_, id)| id)
            .collect()
    }

    fn is_answered_by(&mut self, over: &[String]) -> bool {
        let Some(about) = &mut self.about else {
            return false;
        };
        let was_about = about.len();
        about.retain(|id| !over.contains(id));
        about.is_empty() && was_about > 0
    }

    fn is_about_nothing_known(&self) -> bool {
        self.about.as_ref().is_some_and(Vec::is_empty)
    }
}

impl Live {
    pub(super) fn call_begins(&mut self, by: &Agent, call: &ToolCall) {
        if let Some(id) = call.tool_use_id.clone()
            && !is_subagent(&call.tool_name)
        {
            self.in_terminal.open.push((by.clone(), id));
        }
    }

    pub(super) fn call_is_over(&mut self, id: Option<&str>) {
        let over = self.in_terminal.end(|_, open| Some(open) == id);
        let is_unheard = over.is_empty() && self.in_terminal.is_about_nothing_known();
        if is_unheard || self.in_terminal.is_answered_by(&over) {
            self.answered_in_the_terminal();
        }
    }

    pub(super) fn calls_are_over(&mut self, whose: Whose<'_>) {
        let over = self.in_terminal.end(|by, _| whose.covers(by));
        if self.in_terminal.is_answered_by(&over) {
            self.answered_in_the_terminal();
        }
    }

    pub(super) fn asks_in_the_terminal(&mut self, message: &str) {
        self.in_terminal.asks();
        self.needs_you(shorten(message, SUMMARY));
    }

    pub(super) fn was_seen_to_ask(&mut self) {
        let is_known = self.asks.iter().any(Ask::is_waiting) || self.session.trouble.is_some();
        if !is_known {
            self.in_terminal.asks();
            self.needs_you(Told::WaitsInTheTerminal);
        }
    }

    pub(super) fn answered_in_the_terminal(&mut self) {
        self.in_terminal.about = None;
        if self.session.trouble.is_none() {
            self.resume();
        }
    }
}
