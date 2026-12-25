use std::collections::{HashMap, HashSet, VecDeque};

use ade_core::{EventBus, TraceKind, TracePayload};
use ade_words::Told;
use serde_json::Value;
use tokio::time::Instant;

use super::Live;
use crate::agent::Agent;
use crate::describe::{file_name, shorten};

const TOO_OFTEN: u32 = 3;
const FAR_TOO_OFTEN: u32 = 6;
const REMEMBERED: usize = 64;
const COMPARED: usize = 2_000;
const NAMED: usize = 100;

struct Failure {
    output: String,
    times: u32,
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Circle {
    Command(String),
    File(String),
    Silence,
}

#[derive(Default)]
pub(super) struct Loops {
    failures: HashMap<(Agent, String), Failure>,
    edits: HashMap<String, VecDeque<(String, String)>>,
    waiting: Vec<(Agent, String)>,
    told: HashSet<(Agent, Circle)>,
}

impl Loops {
    fn failed(&mut self, by: &Agent, command: &str, output: &str) -> Option<String> {
        if self.failures.len() >= REMEMBERED {
            self.failures.clear();
        }
        let output = gist(output);
        let known = self
            .failures
            .entry((by.clone(), command.to_owned()))
            .or_insert_with(|| Failure {
                output: String::new(),
                times: 0,
            });
        if known.times > 0 && known.output == output {
            known.times += 1;
        } else {
            *known = Failure { output, times: 1 };
        }
        let command = shorten(command, NAMED);
        let often = match known.times {
            TOO_OFTEN => "three",
            FAR_TOO_OFTEN => "six",
            _ => return None,
        };
        Some(format!(
            "`{command}` has failed {often} times in a row with the same output."
        ))
    }

    fn passed(&mut self, by: &Agent, command: &str) {
        self.failures.remove(&(by.clone(), command.to_owned()));
        let started = format!("`{}` has failed", shorten(command, NAMED));
        self.told.retain(|(agent, circle)| {
            agent != by || !matches!(circle, Circle::Command(told) if told.starts_with(&started))
        });
    }

    fn edited(&mut self, path: &str, before: &str, after: &str) -> Option<String> {
        if self.edits.len() >= REMEMBERED {
            self.edits.clear();
        }
        let edits = self.edits.entry(path.to_owned()).or_default();
        edits.push_back((before.to_owned(), after.to_owned()));
        if edits.len() > 3 {
            edits.pop_front();
        }
        let undoes = |a: &(String, String), b: &(String, String)| a.0 == b.1 && a.1 == b.0;
        let there_and_back =
            edits.len() == 3 && undoes(&edits[0], &edits[1]) && undoes(&edits[1], &edits[2]);
        there_and_back.then(|| {
            format!(
                "The same change to {} was made, taken back and made again.",
                file_name(path)
            )
        })
    }

    fn is_news(&mut self, by: &Agent, circle: Circle) -> bool {
        self.told.insert((by.clone(), circle))
    }

    fn fact_for(&mut self, by: &Agent) -> Option<String> {
        let (mine, others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|(agent, _)| agent == by);
        self.waiting = others;
        let facts: Vec<String> = mine.into_iter().map(|(_, fact)| fact).collect();
        (!facts.is_empty()).then(|| facts.join(" "))
    }
}

fn gist(output: &str) -> String {
    let kept: Vec<char> = output
        .chars()
        .filter(|sign| !sign.is_ascii_digit() && !sign.is_whitespace())
        .collect();
    let from = kept.len().saturating_sub(COMPARED);
    kept[from..].iter().collect()
}

fn text<'a>(input: &'a Value, field: &str) -> &'a str {
    input.get(field).and_then(Value::as_str).unwrap_or_default()
}

impl Live {
    pub(super) fn a_tool_failed(
        &mut self,
        by: &Agent,
        tool: &str,
        input: &Value,
        error: &Value,
        bus: &EventBus,
    ) {
        if tool != "Bash" {
            return;
        }
        let said = error
            .as_str()
            .map_or_else(|| error.to_string(), str::to_owned);
        let command = text(input, "command");
        if let Some(fact) = self.loops.failed(by, command, &said)
            && self.loops.is_news(by, Circle::Command(fact.clone()))
        {
            self.warn(by, Told::GoesInCircles, fact, bus);
        }
    }

    pub(super) fn a_tool_worked(&mut self, by: &Agent, tool: &str, input: &Value, bus: &EventBus) {
        match tool {
            "Bash" if input.get("run_in_background") != Some(&Value::Bool(true)) => {
                self.loops.passed(by, text(input, "command"));
            }
            "Edit" => {
                let (before, after) = (text(input, "old_string"), text(input, "new_string"));
                let path = text(input, "file_path");
                if let Some(fact) = self.loops.edited(path, before, after)
                    && self.loops.is_news(by, Circle::File(path.to_owned()))
                {
                    self.warn(by, Told::GoesInCircles, fact, bus);
                }
            }
            _ => {}
        }
    }

    pub(super) fn notice_silent_subagents(&mut self, now: Instant, bus: &EventBus) {
        for (id, name, minutes) in self.crew.silent(now) {
            let agent = Agent::Sub(id);
            if self.waits_on(&agent)
                || self.tools.is_busy(&agent)
                || !self.loops.is_news(&agent, Circle::Silence)
            {
                continue;
            }
            let fact = format!("The subagent {name} has sent nothing for {minutes} minutes.");
            self.warn(&Agent::Main, Told::SubagentWentSilent, fact, bus);
        }
    }

    fn warn(&mut self, by: &Agent, what: Told, fact: String, bus: &EventBus) {
        let row = self
            .trace_by(by, TraceKind::Error, what)
            .with_payload(TracePayload::Text { text: fact.clone() });
        bus.publish_trace(row.finished());
        self.loops.waiting.push((by.clone(), fact));
    }

    pub(super) fn fact_for(&mut self, by: &Agent) -> Option<Value> {
        let fact = self.loops.fact_for(by)?;
        Some(super::brief::context(
            "PreToolUse",
            &format!("Noticed by Usta: {fact}"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ade_core::TaskSession;

    use super::*;

    #[test]
    fn the_third_same_failure_is_a_circle_and_a_changed_one_is_not() {
        let mut loops = Loops::default();
        let same = "error at 12:01\n3 failed in 0.4s";
        let later = "error at 12:09\n3 failed in 0.7s";
        assert_eq!(loops.failed(&Agent::Main, "make", same), None);
        assert_eq!(loops.failed(&Agent::Main, "make", later), None);
        let fact = loops.failed(&Agent::Main, "make", same).unwrap();
        assert!(fact.starts_with("`make` has failed three times"));
        assert_eq!(loops.failed(&Agent::Main, "make", same), None);
        assert_eq!(loops.failed(&Agent::Main, "make", same), None);
        let fact = loops.failed(&Agent::Main, "make", same).unwrap();
        assert!(fact.starts_with("`make` has failed six times"));

        let mut loops = Loops::default();
        for output in ["missing a", "missing b", "missing a", "missing b"] {
            assert_eq!(loops.failed(&Agent::Main, "make", output), None);
        }
    }

    #[test]
    fn a_success_or_another_agent_starts_the_count_anew() {
        let mut loops = Loops::default();
        let other = Agent::Sub("a1".to_owned());
        loops.failed(&Agent::Main, "make", "no");
        loops.failed(&other, "make", "no");
        loops.failed(&Agent::Main, "make", "no");
        loops.passed(&Agent::Main, "make");
        assert_eq!(loops.failed(&Agent::Main, "make", "no"), None);
        assert_eq!(loops.failed(&other, "make", "no"), None);
    }

    #[test]
    fn a_change_made_taken_back_and_made_again_is_a_circle() {
        let mut loops = Loops::default();
        assert_eq!(loops.edited("/w/cart.rs", "a", "b"), None);
        assert_eq!(loops.edited("/w/cart.rs", "b", "a"), None);
        assert_eq!(loops.edited("/w/other.rs", "a", "b"), None);
        let fact = loops.edited("/w/cart.rs", "a", "b").unwrap();
        assert!(fact.contains("cart.rs"), "{fact}");
        assert_eq!(loops.edited("/w/cart.rs", "b", "c"), None);
    }

    #[test]
    fn every_silent_subagent_is_told_once() {
        let bus = EventBus::new(16);
        let mut heard = bus.subscribe();
        let mut live = Live::new(TaskSession::new("Cart", "", "/w"));
        for id in ["a1", "a2"] {
            live.crew.meet(id, Some("general-purpose"));
            live.crew.works(id);
        }
        let later = Instant::now() + Duration::from_secs(3_600);
        live.notice_silent_subagents(later, &bus);
        live.notice_silent_subagents(later, &bus);
        let mut told = 0;
        while heard.try_recv().is_some() {
            told += 1;
        }
        assert_eq!(told, 2);
    }
}
