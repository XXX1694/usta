use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use serde_json::Value;

const KEPT_PROBLEMS: usize = 100;
const KEPT_REQUESTS: usize = 512;
const SHOWN: usize = 300;
const ICON_NOBODY_ASKED_FOR: &str = "/favicon.ico";

pub(crate) struct Cast {
    pub data: String,
    pub ack: i64,
}

impl Cast {
    pub(crate) fn of(method: &str, params: &mut Value) -> Option<Self> {
        if method != "Page.screencastFrame" {
            return None;
        }
        let ack = params["sessionId"].as_i64()?;
        match params["data"].take() {
            Value::String(data) => Some(Self { data, ack }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Dialog {
    pub leaving: bool,
}

#[derive(Default)]
pub(crate) struct Inbox {
    pub problems: VecDeque<String>,
    pub crashed: bool,
    pub closed: bool,
    pub loads: u64,
    pub leaving: bool,
    whole: String,
    pub dialog: Option<Dialog>,
    requests: HashMap<String, String>,
    unimportant: HashSet<String>,
    under_way: HashSet<String>,
    last_traffic: Option<Instant>,
}

impl Inbox {
    pub(crate) fn is_quiet_for(&self, long: Duration) -> bool {
        let last = self.last_traffic;
        self.under_way.is_empty() && last.is_none_or(|last| last.elapsed() >= long)
    }

    fn traffic(&mut self, method: &str, params: &Value) {
        let request = text(&params["requestId"]);
        match method {
            "Network.requestWillBeSent" => drop(self.under_way.insert(request)),
            "Network.loadingFinished" | "Network.loadingFailed" => {
                self.under_way.remove(&request);
            }
            _ => return,
        }
        self.last_traffic = Some(Instant::now());
    }

    pub(crate) fn take_in(&mut self, method: &str, params: &Value) {
        self.traffic(method, params);
        match method {
            "Runtime.consoleAPICalled" => self.console(params),
            "Runtime.exceptionThrown" => self.exception(params),
            "Log.entryAdded" => self.log(params),
            "Network.requestWillBeSent" => self.request(params),
            "Network.responseReceived" => self.response(params),
            "Network.loadingFailed" => self.failure(params),
            "Page.loadEventFired" => self.loaded(),
            "Page.frameNavigated" => self.navigated(params),
            "Page.frameRequestedNavigation" | "Page.frameStartedLoading" => {
                self.leaving |= text(&params["frameId"]) == self.whole && !self.whole.is_empty();
            }
            "Page.frameStoppedLoading" if text(&params["frameId"]) == self.whole => {
                self.leaving = false;
            }
            "Page.javascriptDialogOpening" => {
                let leaving = text(&params["type"]) == "beforeunload";
                self.dialog = Some(Dialog { leaving });
                self.note(format!("dialog: {}", text(&params["message"])));
            }
            "Inspector.targetCrashed" => {
                self.crashed = true;
                self.note("the page crashed".to_owned());
            }
            _ => {}
        }
    }

    fn loaded(&mut self) {
        self.loads += 1;
        self.leaving = false;
    }

    fn navigated(&mut self, params: &Value) {
        let frame = &params["frame"];
        if frame["parentId"].is_null() {
            self.whole = text(&frame["id"]).to_owned();
        }
        if text(&params["type"]) == "BackForwardCacheRestore" {
            self.loaded();
        }
    }

    fn note(&mut self, problem: String) {
        if self.problems.len() == KEPT_PROBLEMS {
            self.problems.pop_front();
        }
        self.problems.push_back(shortened(&problem));
    }

    fn console(&mut self, params: &Value) {
        let kind = text(&params["type"]);
        if kind != "error" && kind != "assert" {
            return;
        }
        let said: Vec<String> = params["args"]
            .as_array()
            .map(|args| args.iter().map(spoken).collect())
            .unwrap_or_default();
        self.note(format!("console error: {}", said.join(" ")));
    }

    fn exception(&mut self, params: &Value) {
        let details = &params["exceptionDetails"];
        let described = text(&details["exception"]["description"]);
        let first = described.lines().next().unwrap_or_default();
        let what = if first.is_empty() {
            text(&details["text"])
        } else {
            first.to_owned()
        };
        self.note(format!("uncaught: {what}"));
    }

    fn log(&mut self, params: &Value) {
        let entry = &params["entry"];
        if text(&entry["level"]) == "error" && text(&entry["source"]) != "network" {
            self.note(format!("log error: {}", text(&entry["text"])));
        }
    }

    fn request(&mut self, params: &Value) {
        if self.requests.len() >= KEPT_REQUESTS {
            self.requests.clear();
            self.unimportant.clear();
        }
        let request = &params["request"];
        if text(&request["url"]).ends_with(ICON_NOBODY_ASKED_FOR) {
            self.unimportant.insert(text(&params["requestId"]));
            return;
        }
        self.requests.insert(
            text(&params["requestId"]),
            format!("{} {}", text(&request["method"]), text(&request["url"])),
        );
    }

    fn response(&mut self, params: &Value) {
        let status = params["response"]["status"].as_u64().unwrap_or_default();
        if status < 400 || self.unimportant.contains(&text(&params["requestId"])) {
            return;
        }
        let asked = self
            .requests
            .get(&text(&params["requestId"]))
            .cloned()
            .unwrap_or_else(|| text(&params["response"]["url"]));
        self.note(format!("http {status}: {asked}"));
    }

    fn failure(&mut self, params: &Value) {
        let unimportant = self.unimportant.contains(&text(&params["requestId"]));
        if unimportant || params["canceled"].as_bool() == Some(true) {
            return;
        }
        let asked = self
            .requests
            .get(&text(&params["requestId"]))
            .cloned()
            .unwrap_or_default();
        self.note(format!(
            "request failed: {} {asked}",
            text(&params["errorText"])
        ));
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn spoken(argument: &Value) -> String {
    match &argument["value"] {
        Value::Null => text(&argument["description"]),
        Value::String(said) => said.clone(),
        other => other.to_string(),
    }
}

fn shortened(problem: &str) -> String {
    if problem.chars().count() <= SHOWN {
        return problem.to_owned();
    }
    let mut kept: String = problem.chars().take(SHOWN).collect();
    kept.push('…');
    kept
}
