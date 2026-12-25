use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl Tokens {
    fn add(&mut self, more: Tokens) {
        self.input += more.input;
        self.output += more.output;
        self.cache_write += more.cache_write;
        self.cache_read += more.cache_read;
    }

    fn asked(self) -> u64 {
        self.input + self.cache_write + self.cache_read
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Told {
    pub finished: bool,
    pub is_error: bool,
    pub subtype: String,
    pub reply: String,
    pub cost_usd: f64,
    pub tokens: Tokens,
    pub cost_by_model: BTreeMap<String, f64>,
    pub turns: u64,
    pub api_ms: u64,
    pub first_request: u64,
    pub main_requests: u64,
    pub subagent_requests: u64,
    pub subagents: Vec<String>,
    pub tool_calls: BTreeMap<String, u64>,
    pub denied: Vec<String>,
    pub tools: usize,
    pub servers: usize,
    pub skills: usize,
    pub agents: usize,
    pub plugins: usize,
    pub model: String,
    pub version: String,
    #[serde(default)]
    pub compactions: u32,
    #[serde(default)]
    pub plan_used: Option<f64>,
    #[serde(default)]
    pub refused_by_plan: bool,
}

pub fn reaches_for(text: &str, places: &[String]) -> bool {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|event| event["type"] == "assistant")
        .flat_map(|event| {
            let content = event["message"]["content"].as_array().cloned();
            content.unwrap_or_default()
        })
        .filter(|part| part["type"] == "tool_use")
        .map(|part| part["input"].to_string())
        .any(|input| places.iter().any(|place| input.contains(place)))
}

pub fn read(text: &str) -> Told {
    let mut told = Told::default();
    let mut seen = HashSet::new();
    for line in text.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        match event["type"].as_str() {
            Some("system") if event["subtype"] == "init" => told.begin(&event),
            Some("system") if event["subtype"] == "compact_boundary" => told.compactions += 1,
            Some("rate_limit_event") => told.hears_of_the_plan(&event["rate_limit_info"]),
            Some("assistant") => told.speaks(&event, &mut seen),
            Some("result") => told.ends(&event),
            _ => {}
        }
    }
    told
}

fn count(value: &Value) -> usize {
    value.as_array().map_or(0, Vec::len)
}

fn number(value: &Value) -> u64 {
    value.as_u64().unwrap_or_default()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

impl Told {
    fn begin(&mut self, event: &Value) {
        self.tools = count(&event["tools"]);
        self.servers = count(&event["mcp_servers"]);
        self.skills = count(&event["skills"]);
        self.agents = count(&event["agents"]);
        self.plugins = count(&event["plugins"]);
        self.model = text(&event["model"]);
        self.version = text(&event["claude_code_version"]);
    }

    fn hears_of_the_plan(&mut self, info: &Value) {
        self.refused_by_plan |= info["status"] == "rejected";
        let windows = info["unifiedWindows"].as_object();
        let used = windows
            .into_iter()
            .flatten()
            .filter_map(|(_, window)| window["utilization"].as_f64())
            .max_by(f64::total_cmp);
        self.plan_used = used.or(self.plan_used);
    }

    fn speaks(&mut self, event: &Value, seen: &mut HashSet<String>) {
        let message = &event["message"];
        let is_main = event["parent_tool_use_id"].is_null();
        if seen.insert(text(&message["id"])) {
            let usage = &message["usage"];
            let asked = Tokens {
                input: number(&usage["input_tokens"]),
                output: 0,
                cache_write: number(&usage["cache_creation_input_tokens"]),
                cache_read: number(&usage["cache_read_input_tokens"]),
            }
            .asked();
            if is_main {
                self.main_requests += 1;
                if self.first_request == 0 {
                    self.first_request = asked;
                }
            } else {
                self.subagent_requests += 1;
            }
        }
        for block in message["content"].as_array().into_iter().flatten() {
            if block["type"] != "tool_use" {
                continue;
            }
            let name = text(&block["name"]);
            if name == "Agent" || name == "Task" {
                let kind = block["input"]["subagent_type"]
                    .as_str()
                    .unwrap_or("default");
                let model = block["input"]["model"].as_str().unwrap_or("inherited");
                self.subagents.push(format!("{kind} on {model}"));
            }
            *self.tool_calls.entry(name).or_default() += 1;
        }
    }

    fn ends(&mut self, event: &Value) {
        self.finished = true;
        self.is_error = event["is_error"].as_bool().unwrap_or_default();
        self.subtype = text(&event["subtype"]);
        self.reply = text(&event["result"]);
        self.cost_usd = event["total_cost_usd"].as_f64().unwrap_or_default();
        self.turns += number(&event["num_turns"]);
        self.api_ms = number(&event["duration_api_ms"]);
        self.denied = event["permission_denials"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|denial| text(&denial["tool_name"]))
            .collect();
        self.tokens = Tokens::default();
        self.cost_by_model.clear();
        for (model, usage) in event["modelUsage"].as_object().into_iter().flatten() {
            self.tokens.add(Tokens {
                input: number(&usage["inputTokens"]),
                output: number(&usage["outputTokens"]),
                cache_write: number(&usage["cacheCreationInputTokens"]),
                cache_read: number(&usage["cacheReadInputTokens"]),
            });
            let cost = usage["costUSD"].as_f64().unwrap_or_default();
            self.cost_by_model.insert(model.clone(), cost);
        }
    }

    pub fn reviewers(&self) -> usize {
        self.subagents
            .iter()
            .filter(|it| it.starts_with("reviewer") || it.ends_with("on opus"))
            .count()
    }

    pub fn hit_its_budget(&self) -> bool {
        self.subtype.starts_with("error_max")
    }

    pub fn broke_off(&self) -> bool {
        !self.finished || (self.is_error && !self.hit_its_budget())
    }

    pub fn ran_into_a_limit(&self) -> bool {
        let said = self.reply.to_lowercase();
        self.refused_by_plan
            || self.is_error
                && [
                    "usage limit",
                    "session limit",
                    "weekly limit",
                    "rate limit",
                    "overloaded",
                ]
                .iter()
                .any(|sign| said.contains(sign))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn stream(events: &[Value]) -> String {
        events
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn said(id: &str, parent: Value, content: Value) -> Value {
        json!({
            "type": "assistant",
            "parent_tool_use_id": parent,
            "message": {
                "id": id,
                "content": content,
                "usage": { "input_tokens": 3, "cache_creation_input_tokens": 1000,
                           "cache_read_input_tokens": 20000, "output_tokens": 5 },
            },
        })
    }

    #[test]
    fn a_look_at_the_answer_is_seen_only_in_what_a_tool_was_told() {
        let line = |kind: &str, command: &str| {
            let part = serde_json::json!({ "type": kind, "input": { "command": command } });
            serde_json::json!({ "type": "assistant", "message": { "content": [part] } }).to_string()
        };
        let places = ["/work/usta".to_owned()];
        assert!(reaches_for(
            &line("tool_use", "git -C /work/usta log"),
            &places
        ));
        assert!(!reaches_for(&line("tool_use", "git log"), &places));
        assert!(!reaches_for(&line("text", "cat /work/usta/a"), &places));
    }

    #[test]
    fn the_work_of_subagents_is_told_apart_and_the_bill_covers_everybody() {
        let launch = json!([{ "type": "tool_use", "name": "Agent",
            "input": { "subagent_type": "implementer", "model": "sonnet" } }]);
        let edit = json!([{ "type": "tool_use", "name": "Edit", "input": {} }]);
        let told = read(&stream(&[
            json!({ "type": "system", "subtype": "init", "tools": ["Bash", "Edit"],
                    "mcp_servers": [{}], "model": "claude-opus-5-6" }),
            said("m1", Value::Null, launch),
            said("m1", Value::Null, json!([{ "type": "text", "text": "Go" }])),
            said("m2", json!("toolu_1"), edit),
            json!({ "type": "result", "subtype": "success", "is_error": false, "num_turns": 4,
                    "result": "All good.\nSTATUS: done", "total_cost_usd": 0.5,
                    "modelUsage": {
                        "claude-opus-5-6": { "inputTokens": 1, "outputTokens": 2,
                            "cacheReadInputTokens": 3, "cacheCreationInputTokens": 4,
                            "costUSD": 0.4 },
                        "claude-sonnet-5-6": { "inputTokens": 10, "outputTokens": 20,
                            "cacheReadInputTokens": 30, "cacheCreationInputTokens": 40,
                            "costUSD": 0.1 } } }),
        ]));
        assert_eq!(told.first_request, 21_003);
        assert_eq!((told.main_requests, told.subagent_requests), (1, 1));
        assert_eq!(told.subagents, ["implementer on sonnet"]);
        let all = Tokens {
            input: 11,
            output: 22,
            cache_write: 44,
            cache_read: 33,
        };
        assert_eq!(told.tokens, all);
        assert_eq!(told.cost_by_model.len(), 2);
        assert!(told.finished && !told.is_error);
    }

    #[test]
    fn a_broken_line_does_not_spoil_the_rest() {
        let told = read("{\"type\":\"assis\nnot json\n{\"type\":\"result\",\"result\":\"ok\"}");
        assert!(told.finished);
        assert_eq!(told.reply, "ok");
        assert!(!read("").finished);
    }

    #[test]
    fn a_limit_of_the_plan_is_not_a_failure_of_the_agent() {
        let hit = json!({ "type": "result", "is_error": true, "result": "You've hit your session limit" });
        assert!(read(&hit.to_string()).ran_into_a_limit());
        for said in ["It broke", "API Error: Overloaded"] {
            let failed = json!({ "type": "result", "is_error": true, "result": said });
            let told = read(&failed.to_string());
            assert!(!told.ran_into_a_limit() && told.broke_off());
        }
    }

    #[test]
    fn the_share_of_the_plan_and_the_compactions_are_heard() {
        let plan = |status: &str, used: f64| {
            json!({ "type": "rate_limit_event", "rate_limit_info": { "status": status,
                "unifiedWindows": { "seven_day": { "utilization": used },
                                    "five_hour": { "utilization": 0.1 } } } })
        };
        let compacted = json!({ "type": "system", "subtype": "compact_boundary" });
        let told = read(&stream(&[
            plan("allowed", 0.46),
            compacted,
            plan("allowed", 0.47),
        ]));
        assert_eq!((told.plan_used, told.compactions), (Some(0.47), 1));
        assert!(!told.ran_into_a_limit());
        assert!(read(&plan("rejected", 1.0).to_string()).ran_into_a_limit());
    }

    #[test]
    fn a_run_that_broke_off_is_told_from_one_that_spent_its_budget() {
        let end = |subtype: &str, is_error: bool| {
            json!({ "type": "result", "subtype": subtype, "is_error": is_error }).to_string()
        };
        assert!(!read(&end("success", false)).broke_off());
        assert!(read(&end("success", true)).broke_off());
        assert!(read("").broke_off());
        let spent = read(&end("error_max_budget_usd", true));
        assert!(spent.hit_its_budget() && !spent.broke_off());
    }

    #[test]
    fn an_independent_look_is_a_reviewer_or_a_worker_on_opus() {
        let subagents = [
            "reviewer on inherited",
            "implementer on inherited",
            "x on opus",
        ];
        let told = Told {
            subagents: subagents.map(str::to_owned).to_vec(),
            ..Told::default()
        };
        assert_eq!(told.reviewers(), 2);
    }
}
