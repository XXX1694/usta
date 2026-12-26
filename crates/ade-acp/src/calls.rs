use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

use ade_bridge::{HookKind, ToolCall};
use serde_json::Value;

use crate::allow::What;
use crate::command::told_beside;
use crate::deed::{By, Deed, all_at_once, becomes, deeds};
use crate::ended::ended;
use crate::said::{Call, Kind, Status, word};

const MOST_OPEN: usize = 256;
const REMEMBERED: usize = 256;
const LONG_TEXT: usize = 64 * 1024;

struct Known {
    call: Call,
    begun: Vec<Deed>,
}

#[derive(Debug, Default)]
pub(crate) struct Told {
    pub(crate) kinds: Vec<HookKind>,
    pub(crate) now: Option<Now>,
}

#[derive(Debug)]
pub(crate) struct Now {
    pub(crate) call: ToolCall,
    pub(crate) what: Vec<What>,
    pub(crate) acts: bool,
    pub(crate) is_over: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Wanted {
    pub(crate) what: Vec<What>,
    pub(crate) becomes: Vec<(PathBuf, String)>,
}

pub(crate) struct Calls {
    by: By,
    open: HashMap<String, Known>,
    order: VecDeque<String>,
    over: VecDeque<String>,
}

fn joined(known: &mut Call, news: Call) {
    known.title = news.title.or(known.title.take());
    known.name = news.name.or(known.name.take());
    known.kind = news.kind.or(known.kind);
    known.status = news.status.or(known.status);
    known.content = news.content.or(known.content.take());
    known.locations = news.locations.or(known.locations.take());
    let told = |value: Option<Value>| value.filter(|value| !value.is_null());
    known.raw_input = told(news.raw_input).or(known.raw_input.take());
    known.raw_output = told(news.raw_output).or(known.raw_output.take());
    known.meta = news.meta.or(known.meta.take());
    known.beside = news.beside.or(known.beside.take());
}

impl Deed {
    pub(crate) fn call(&self, id: &str) -> ToolCall {
        ToolCall {
            tool_name: self.tool.clone(),
            tool_input: self.input.clone(),
            tool_use_id: Some(id.to_owned()),
            named: None,
        }
    }

    pub(crate) fn what(&self) -> Option<What> {
        What::of(&self.tool, &self.input)
    }
}

fn whats(deeds: &[Deed]) -> Vec<What> {
    let whats = deeds.iter().filter_map(Deed::what);
    whats.filter(What::acts).collect()
}

fn is_over(status: Option<Status>) -> bool {
    matches!(status, Some(Status::Completed | Status::Failed))
}

fn acts(call: &Call, what: &[What]) -> bool {
    let kinds = [Kind::Execute, Kind::Edit, Kind::Delete, Kind::Move];
    !what.is_empty() || call.kind.is_some_and(|kind| kinds.contains(&kind))
}

pub(crate) fn terminal_in(call: &Call) -> Option<&str> {
    let mut parts = call.content.iter().flatten();
    let shown = parts.find(|part| word(part, "type") == Some("terminal"))?;
    word(shown, "terminalId")
}

impl Calls {
    pub(crate) fn of(by: By) -> Self {
        Self {
            by,
            open: HashMap::new(),
            order: VecDeque::new(),
            over: VecDeque::new(),
        }
    }

    pub(crate) fn anew(&self) -> Self {
        Self::of(self.by.clone())
    }

    pub(crate) fn is_anything_open(&self) -> bool {
        self.open.values().any(|known| !known.begun.is_empty())
    }

    pub(crate) fn takes(&mut self, news: Call) -> Told {
        let id = news.tool_call_id.clone();
        if self.over.contains(&id) {
            return Told::default();
        }
        self.learns(news);
        let Some(known) = self.open.get(&id) else {
            return Told::default();
        };
        let status = known.call.status.unwrap_or(Status::Pending);
        if status == Status::Pending {
            return Told::default();
        }
        let is_over = status != Status::InProgress;
        let deeds = deeds(&known.call, &self.by);
        let what = whats(&deeds);
        let now = Now {
            call: deeds[0].call(&id),
            acts: acts(&known.call, &what) && status != Status::Failed,
            what,
            is_over,
        };
        let mut kinds = self.begins(&id);
        if is_over {
            kinds.extend(self.ends(&id, deeds));
        }
        let now = Some(now);
        Told { kinds, now }
    }

    pub(crate) fn is_not_told(&mut self, id: &str) {
        self.open.remove(id);
        self.order.retain(|open| open != id);
        self.forgets_in_time(id);
    }

    pub(crate) fn runs(&self, command: &str) -> bool {
        self.open.values().any(|known| {
            let begun = known.begun.first().and_then(Deed::what);
            matches!(begun, Some(What::Command(line)) if line == command)
        })
    }

    fn forgets_in_time(&mut self, id: &str) {
        if self.over.len() == REMEMBERED {
            self.over.pop_front();
        }
        self.over.push_back(id.to_owned());
    }

    fn learns(&mut self, mut news: Call) {
        if !is_over(news.status) {
            news.beside = told_beside(&news);
        }
        let id = news.tool_call_id.clone();
        if let Some(known) = self.open.get_mut(&id) {
            joined(&mut known.call, news);
            return;
        }
        if self.order.len() == MOST_OPEN
            && let Some(oldest) = self.order.pop_front()
        {
            self.open.remove(&oldest);
        }
        self.order.push_back(id.clone());
        let mut call = Call::default();
        joined(&mut call, news);
        let begun = Vec::new();
        self.open.insert(id, Known { call, begun });
    }

    fn begins(&mut self, id: &str) -> Vec<HookKind> {
        let Some(known) = self.open.get_mut(id) else {
            return Vec::new();
        };
        if !known.begun.is_empty() {
            return Vec::new();
        }
        known.begun = deeds(&known.call, &self.by);
        let first = known.begun.first();
        let first = first.map(|deed| HookKind::PreToolUse(deed.call(id)));
        first.into_iter().collect()
    }

    fn ends(&mut self, id: &str, now: Vec<Deed>) -> Vec<HookKind> {
        let Some(known) = self.open.remove(id) else {
            return Vec::new();
        };
        self.order.retain(|open| open != id);
        self.forgets_in_time(id);
        let is_as_begun = known.begun.first().map(|deed| &deed.tool) == Some(&now[0].tool);
        let deeds = if is_as_begun { now } else { known.begun };
        let ended = deeds.into_iter().map(|deed| ended(id, &known.call, deed));
        ended.collect()
    }

    pub(crate) fn asks(&mut self, news: Call) -> Option<(Vec<HookKind>, ToolCall, Wanted)> {
        let id = news.tool_call_id.clone();
        self.learns(news);
        let told = self.begins(&id);
        let known = self.open.get_mut(&id)?;
        known.begun = deeds(&known.call, &self.by);
        let deed = all_at_once(&known.begun, &known.call, &self.by.whose);
        let wanted = Wanted {
            what: known.begun.iter().filter_map(Deed::what).collect(),
            becomes: becomes(&known.call),
        };
        Some((told, deed.call(&id), wanted))
    }

    pub(crate) fn turn_is_over(&mut self) {
        self.open.clear();
        self.order.clear();
    }
}

pub(crate) fn is_long(call: &Call) -> bool {
    let parts = call.content.iter().flatten();
    let texts = parts.flat_map(|part| [part.get("oldText"), part.get("newText")]);
    let texts = texts.flatten().filter_map(Value::as_str);
    texts.map(str::len).sum::<usize>() > LONG_TEXT
}

#[cfg(test)]
mod tests {
    use serde::Deserialize as _;
    use serde_json::json;

    use super::*;

    fn calls() -> Calls {
        Calls::of(By {
            whose: "gemini".to_owned(),
            at: "/work/harbor".into(),
            titles_are_commands: true,
        })
    }

    fn told(calls: &mut Calls, news: Value) -> Vec<HookKind> {
        calls.takes(Call::deserialize(news).unwrap()).kinds
    }

    #[test]
    fn a_call_begins_once_it_runs_and_ends_once() {
        let mut calls = calls();
        let first = json!({ "toolCallId": "t1", "kind": "execute", "title": "Tests" });
        assert_eq!(told(&mut calls, first), []);
        let runs = json!({
            "toolCallId": "t1", "status": "in_progress", "rawInput": { "command": "make test" },
        });
        let begun = told(&mut calls, runs.clone());
        assert!(
            matches!(&begun[..], [HookKind::PreToolUse(call)]
                if call.tool_name == "Bash" && call.tool_input["command"] == "make test"
                    && call.tool_use_id.as_deref() == Some("t1")),
            "{begun:?}"
        );
        assert_eq!(told(&mut calls, runs), []);
        let done = json!({ "toolCallId": "t1", "status": "completed", "rawInput": null, "content": [
            { "type": "content", "content": { "type": "text", "text": "12 passed" } },
        ] });
        let ended = told(&mut calls, done.clone());
        assert!(
            matches!(&ended[..], [HookKind::PostToolUse { tool_response, tool_input, .. }]
                if tool_response["stdout"] == "12 passed"
                    && tool_input["command"] == "make test"),
            "{ended:?}"
        );
        assert_eq!(told(&mut calls, done), []);
    }

    #[test]
    fn a_call_nobody_heard_of_is_begun_and_ended_at_once() {
        let failed = json!({
            "toolCallId": "t9", "status": "failed", "kind": "execute",
            "rawInput": { "command": "make" }, "rawOutput": { "exitCode": 2, "stderr": "no rule" },
        });
        let told = told(&mut calls(), failed);
        let [
            HookKind::PreToolUse(_),
            HookKind::PostToolUseFailure { error, .. },
        ] = &told[..]
        else {
            panic!("{told:?}");
        };
        assert_eq!(error, "Exit code 2\nno rule");
    }

    #[test]
    fn every_file_of_a_change_is_told() {
        let news = json!({ "toolCallId": "e", "kind": "edit", "status": "completed", "content": [
            { "type": "diff", "path": "/w/a", "oldText": "1\n", "newText": "2\n" },
            { "type": "diff", "path": "/w/b", "newText": "b\n" },
        ] });
        let told = told(&mut calls(), news);
        let ended = |kind: &&HookKind| matches!(kind, HookKind::PostToolUse { .. });
        assert_eq!(told.iter().filter(ended).count(), 2);
        assert_eq!(told.len(), 3);
    }

    #[test]
    fn a_card_is_made_of_the_call_as_it_came_with_the_question() {
        let mut calls = calls();
        let early = json!({
            "toolCallId": "t1", "kind": "execute", "status": "in_progress", "title": "make test",
        });
        told(&mut calls, early);
        let asked = json!({
            "toolCallId": "t1", "kind": "execute", "status": "pending", "title": "make ship",
        });
        let (_, call, wanted) = calls.asks(Call::deserialize(asked).unwrap()).unwrap();
        assert_eq!(call.tool_input["command"], "make ship");
        assert_eq!(wanted.what, [What::Command("make ship".to_owned())]);
    }

    #[test]
    fn what_was_printed_does_not_move_a_command_to_another_folder() {
        let mut calls = calls();
        let beside = |text: &str| json!([{ "content": { "type": "text", "text": text } }]);
        let begun = json!({
            "toolCallId": "t1", "kind": "execute", "status": "in_progress",
            "title": "make", "content": beside("[in app]"),
        });
        told(&mut calls, begun);
        let done = json!({
            "toolCallId": "t1", "status": "completed", "title": "make",
            "content": beside("[in ../other]"),
        });
        let ended = told(&mut calls, done);
        let [HookKind::PostToolUse { tool_input, .. }] = &ended[..] else {
            panic!("{ended:?}");
        };
        assert_eq!(tool_input["command"], "cd /work/harbor/app && make");
    }

    #[test]
    fn calls_that_never_end_do_not_pile_up() {
        let mut calls = calls();
        for number in 0..2_000 {
            let id = format!("t{number}");
            told(
                &mut calls,
                json!({ "toolCallId": id, "status": "in_progress" }),
            );
        }
        assert_eq!(
            (calls.open.len(), calls.order.len()),
            (MOST_OPEN, MOST_OPEN)
        );
    }
}
