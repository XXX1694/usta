use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

use ade_bridge::{HookKind, ToolCall};
use serde_json::{Value, json};

use crate::deed::{Deed, deeds};
use crate::said::{Call, Status, seen, text_of};

const MOST_OPEN: usize = 256;
const REMEMBERED: usize = 256;
const LONG_TEXT: usize = 64 * 1024;

struct Known {
    call: Call,
    begun: Vec<Deed>,
}

pub(crate) struct Calls {
    whose: String,
    at: PathBuf,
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
}

fn began(id: &str, deed: &Deed) -> HookKind {
    HookKind::PreToolUse(ToolCall {
        tool_name: deed.tool.clone(),
        tool_input: deed.input.clone(),
        tool_use_id: Some(id.to_owned()),
        named: None,
    })
}

fn printed(call: &Call) -> String {
    let parts = call.content.iter().flatten();
    let texts: Vec<String> = parts
        .filter_map(|part| text_of(part.get("content")?))
        .collect();
    if !texts.is_empty() {
        return texts.join("\n");
    }
    match &call.raw_output {
        None => String::new(),
        Some(Value::String(text)) => seen(text),
        Some(other) => {
            let known = ["stdout", "output", "stderr", "text"];
            let known = known.iter().filter_map(|key| other.get(key)?.as_str());
            let known: Vec<String> = known.map(seen).collect();
            match known.is_empty() {
                true => other.to_string(),
                false => known.join("\n"),
            }
        }
    }
}

fn exit_code(call: &Call) -> Option<i64> {
    let output = call.raw_output.as_ref()?;
    let known = ["exitCode", "exit_code"].into_iter();
    known.filter_map(|key| output.get(key)?.as_i64()).next()
}

fn ended(id: &str, call: &Call, deed: Deed) -> HookKind {
    let code = exit_code(call).filter(|code| *code != 0);
    let has_failed = call.status == Some(Status::Failed) || code.is_some();
    if has_failed {
        let said = printed(call);
        let error = match code {
            Some(code) => format!("Exit code {code}\n{said}"),
            None => said,
        };
        return HookKind::PostToolUseFailure {
            tool_name: deed.tool,
            tool_input: deed.input,
            tool_use_id: Some(id.to_owned()),
            error: error.trim_end().into(),
            is_interrupt: false,
        };
    }
    let response = match deed.done {
        Value::Null => json!({ "stdout": printed(call) }),
        done => done,
    };
    HookKind::PostToolUse {
        tool_name: deed.tool,
        tool_input: deed.input,
        tool_use_id: Some(id.to_owned()),
        tool_response: response,
        duration_ms: None,
    }
}

impl Calls {
    pub(crate) fn of(whose: &str, at: &Path) -> Self {
        Self {
            whose: whose.to_owned(),
            at: at.to_owned(),
            open: HashMap::new(),
            order: VecDeque::new(),
            over: VecDeque::new(),
        }
    }

    pub(crate) fn anew(&self) -> Self {
        Self::of(&self.whose, &self.at)
    }

    pub(crate) fn is_anything_open(&self) -> bool {
        self.open.values().any(|known| !known.begun.is_empty())
    }

    pub(crate) fn takes(&mut self, news: Call) -> Vec<HookKind> {
        let id = news.tool_call_id.clone();
        if self.over.contains(&id) {
            return Vec::new();
        }
        self.learns(news);
        let Some(known) = self.open.get(&id) else {
            return Vec::new();
        };
        let status = known.call.status.unwrap_or(Status::Pending);
        if status == Status::Pending {
            return Vec::new();
        }
        let mut told = self.begins(&id);
        if status != Status::InProgress {
            told.extend(self.ends(&id));
        }
        told
    }

    fn learns(&mut self, news: Call) {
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
        known.begun = deeds(&known.call, &self.whose, &self.at);
        let first = known.begun.first();
        first.map(|deed| began(id, deed)).into_iter().collect()
    }

    fn ends(&mut self, id: &str) -> Vec<HookKind> {
        let Some(known) = self.open.remove(id) else {
            return Vec::new();
        };
        self.order.retain(|open| open != id);
        if self.over.len() == REMEMBERED {
            self.over.pop_front();
        }
        self.over.push_back(id.to_owned());
        let now = deeds(&known.call, &self.whose, &self.at);
        let is_as_begun = known.begun.first().map(|deed| &deed.tool) == Some(&now[0].tool);
        let deeds = if is_as_begun { now } else { known.begun };
        let ended = deeds.into_iter().map(|deed| ended(id, &known.call, deed));
        ended.collect()
    }

    pub(crate) fn asks(&mut self, news: Call) -> (Vec<HookKind>, Option<Deed>) {
        let id = news.tool_call_id.clone();
        self.learns(news);
        let told = self.begins(&id);
        let known = self.open.get(&id);
        (told, known.and_then(|known| known.begun.first().cloned()))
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

    use super::*;

    fn calls() -> Calls {
        Calls::of("gemini", Path::new("/work/harbor"))
    }

    fn told(calls: &mut Calls, news: Value) -> Vec<HookKind> {
        calls.takes(Call::deserialize(news).unwrap())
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
