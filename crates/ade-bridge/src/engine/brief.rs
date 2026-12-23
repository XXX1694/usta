use ade_core::{GateStatus, TaskState};
use serde_json::{Value, json};

use super::Live;
use crate::agent::Agent;
use crate::describe::shorten;
use crate::event::HookKind;

const LONGEST: usize = 1_500;
const GOAL: usize = 300;
const TITLE: usize = 90;
const MOST_TASKS: usize = 10;
const MOST_FILES: usize = 12;
const HEAD: &str = "Facts Usta kept about this session:";

pub(super) fn context(event: &str, text: &str) -> Value {
    json!({ "hookSpecificOutput": { "hookEventName": event, "additionalContext": text } })
}

impl Live {
    pub(super) fn brief(&self, kind: &HookKind, by: &Agent) -> Option<Value> {
        let (event, facts) = match kind {
            HookKind::SessionStart { source }
                if matches!(source.as_str(), "compact" | "resume") =>
            {
                ("SessionStart", self.facts_for_the_main_agent())
            }
            HookKind::SubagentStart => ("SubagentStart", self.facts_for_a_subagent(by)),
            _ => return None,
        };
        (!facts.is_empty()).then(|| {
            let text = format!("{HEAD}\n{}", facts.join("\n"));
            context(event, &shorten_lines(&text))
        })
    }

    fn facts_for_the_main_agent(&self) -> Vec<String> {
        let known = [
            self.plan(),
            self.changed(),
            self.checks(),
            self.others(None),
        ];
        let known: Vec<String> = known.into_iter().flatten().collect();
        if known.is_empty() {
            return known;
        }
        self.goal().into_iter().chain(known).collect()
    }

    fn facts_for_a_subagent(&self, by: &Agent) -> Vec<String> {
        let known = [self.changed(), self.others(Some(by))];
        known.into_iter().flatten().collect()
    }

    fn goal(&self) -> Option<String> {
        let asked = self.asked.as_deref().unwrap_or(&self.session.prompt);
        let asked = asked.split_whitespace().collect::<Vec<_>>().join(" ");
        (!asked.is_empty()).then(|| format!("- Asked last: {}", shorten(&asked, GOAL)))
    }

    fn plan(&self) -> Option<String> {
        let tasks = &self.session.tasks;
        if tasks.is_empty() {
            return None;
        }
        let done = |state| tasks.iter().filter(|task| task.state == state).count();
        let mut text = format!(
            "- Task list, {} of {} done:",
            done(TaskState::Done),
            tasks.len()
        );
        let open = tasks.iter().filter(|task| task.state != TaskState::Done);
        for task in open.take(MOST_TASKS) {
            let state = match task.state {
                TaskState::InProgress => "in progress",
                _ => "open",
            };
            text.push_str(&format!("\n  - {state}: {}", shorten(&task.title, TITLE)));
        }
        Some(text)
    }

    fn changed(&self) -> Option<String> {
        if self.touched.is_empty() {
            return None;
        }
        let root = self.session.project_root.to_string_lossy();
        let shown: Vec<&str> = self
            .touched
            .iter()
            .rev()
            .take(MOST_FILES)
            .map(|path| {
                path.strip_prefix(&*root)
                    .unwrap_or(path)
                    .trim_start_matches('/')
            })
            .collect();
        let more = self.touched.len().saturating_sub(shown.len());
        let more = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        Some(format!("- Files edited so far: {}{more}", shown.join(", ")))
    }

    fn checks(&self) -> Option<String> {
        let failed = self.gate_memory.failed_names();
        match self.session.gate_status {
            GateStatus::Passed => {
                Some("- The project's checks passed at the last stop.".to_owned())
            }
            GateStatus::Failed if !failed.is_empty() => Some(format!(
                "- The project's checks failed at the last stop: {}.",
                failed.join(", ")
            )),
            _ => None,
        }
    }

    fn others(&self, but: Option<&Agent>) -> Option<String> {
        let names = self.crew.at_work(but);
        (!names.is_empty()).then(|| format!("- Subagents at work now: {}", names.join(", ")))
    }
}

fn shorten_lines(text: &str) -> String {
    let mut kept = String::new();
    for line in text.lines() {
        if kept.chars().count() + line.chars().count() + 1 > LONGEST {
            break;
        }
        if !kept.is_empty() {
            kept.push('\n');
        }
        kept.push_str(line);
    }
    kept
}
