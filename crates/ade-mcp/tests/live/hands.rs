use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{EventBus, SessionId};
use ade_devices::live::Pace;
use ade_mcp::{Asked, ThisMac, Toolbox};
use serde_json::{Value, json};
use tempfile::TempDir;

pub struct Agent {
    pub toolbox: Toolbox,
    pub session: SessionId,
    _home: TempDir,
}

#[derive(Default)]
pub struct Times(Vec<Duration>);

impl Times {
    pub fn add(&mut self, time: Duration) {
        self.0.push(time);
    }

    pub fn told(&self) -> String {
        let mut sorted = self.0.clone();
        sorted.sort();
        let at = |share: f64| {
            let last = sorted.len().saturating_sub(1);
            let place = (last as f64 * share).round() as usize;
            sorted.get(place).copied().unwrap_or_default().as_millis()
        };
        format!("median {:>5} ms, p95 {:>5} ms", at(0.5), at(0.95))
    }
}

impl Agent {
    pub fn new() -> Self {
        let home = TempDir::new().unwrap();
        let machine = Arc::new(ThisMac::default());
        Self {
            toolbox: Toolbox::on(EventBus::new(4_096), home.path(), machine),
            session: SessionId::new(),
            _home: home,
        }
    }

    pub fn told(&self, tool: &str, arguments: Value) -> String {
        let reply = self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments,
            tool_use: None,
        });
        assert!(!reply.failed, "{tool}: {}", reply.text);
        reply.text
    }

    pub fn timed(&self, tool: &str, arguments: Value) -> (String, Duration) {
        let begun = Instant::now();
        (self.told(tool, arguments), begun.elapsed())
    }

    pub fn watched(&self, pace: Pace) {
        for screen in self.toolbox.viewport(self.session).screens() {
            screen.live().pace(pace);
        }
    }
}

pub fn reference(outline: &str, wanted: &str) -> Option<String> {
    let line = outline
        .lines()
        .find(|line| line.contains(wanted) && line.contains(" ["))?;
    let from = line.rfind(" [")? + 2;
    Some(line[from..].trim_end_matches(']').to_owned())
}

pub fn two_calls(agent: &Agent, tool: &str, arguments: Value, times: &mut [Times; 3]) -> String {
    let (_, acting) = agent.timed(tool, arguments);
    let (outline, reading) = agent.timed("get_accessibility_tree", json!({}));
    times[0].add(acting);
    times[1].add(reading);
    times[2].add(acting + reading);
    outline
}

pub fn one_call(agent: &Agent, tool: &str, arguments: Value, times: &mut Times) -> String {
    let (answer, took) = agent.timed(tool, arguments);
    times.add(took);
    answer
}

pub fn say(what: &str, times: &[Times; 3]) {
    println!("=== {what}");
    for (part, times) in ["act ", "read", "both"].iter().zip(times) {
        println!("    {part}: {}", times.told());
    }
}
