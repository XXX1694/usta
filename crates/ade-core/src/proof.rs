use std::fmt::Write as _;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::SessionId;
use crate::session::GateStatus;
use crate::time;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const SCREENS: [&str; 14] = [
    "html",
    "css",
    "scss",
    "tsx",
    "jsx",
    "vue",
    "svelte",
    "swift",
    "dart",
    "kt",
    "xml",
    "xib",
    "storyboard",
    "astro",
];
const TESTING: [&str; 12] = [
    " test", "test ", "pytest", "unittest", "vitest", "jest", "analyze", "clippy", "tsc", "lint",
    " check", "verify",
];
const MOST: usize = 200;
const LINE: usize = 240;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenCheck {
    pub name: String,
    pub command: String,
    pub passed: bool,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenOnDevice {
    pub what: String,
    pub passed: Option<bool>,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proof {
    pub session_id: SessionId,
    pub asked: String,
    pub began_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    #[serde(default)]
    pub changes: Vec<ProvenChange>,
    #[serde(default)]
    pub checks: Vec<ProvenCheck>,
    #[serde(default)]
    pub ran: Vec<ProvenCheck>,
    #[serde(default)]
    pub seen: Vec<SeenOnDevice>,
    #[serde(default)]
    pub helpers: u32,
    #[serde(default)]
    pub said: Option<String>,
    #[serde(default)]
    pub changed_at: Option<DateTime<Utc>>,
}

fn short(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= LINE {
        return line;
    }
    let kept: String = line.chars().take(LINE).collect();
    format!("{kept}…")
}

fn latest(checks: &mut Vec<ProvenCheck>, check: ProvenCheck) {
    checks.retain(|known| known.command != check.command || known.name != check.name);
    if checks.len() < MOST {
        checks.push(check);
    }
}

impl Proof {
    pub fn begins(session_id: SessionId, asked: &str, at: DateTime<Utc>) -> Self {
        Self {
            session_id,
            asked: asked.trim().to_owned(),
            began_at: at,
            ended_at: at,
            changes: Vec::new(),
            checks: Vec::new(),
            ran: Vec::new(),
            seen: Vec::new(),
            helpers: 0,
            said: None,
            changed_at: None,
        }
    }

    pub fn hear(&mut self, event: &TraceEvent) {
        if event.is_running() {
            return;
        }
        let at = event.finished_at.unwrap_or(event.started_at);
        self.ended_at = self.ended_at.max(at);
        match &event.payload {
            TracePayload::FileEdit {
                path,
                added,
                removed,
                ..
            } => {
                self.changed_at = self.changed_at.max(Some(at));
                self.edited(path, *added, *removed);
            }
            TracePayload::Gate {
                check,
                command,
                status: status @ (GateStatus::Passed | GateStatus::Failed),
                ..
            } => latest(
                &mut self.checks,
                ProvenCheck {
                    name: check.clone(),
                    command: command.clone(),
                    passed: *status == GateStatus::Passed,
                    at,
                },
            ),
            TracePayload::Command {
                command, exit_code, ..
            } if TESTING.iter().any(|sign| command.contains(sign)) => {
                if let Some(code) = exit_code {
                    let command = short(command);
                    latest(
                        &mut self.ran,
                        ProvenCheck {
                            name: String::new(),
                            command,
                            passed: *code == 0,
                            at,
                        },
                    );
                }
            }
            TracePayload::Device {
                action,
                detail,
                capture,
                ..
            } => self.looked(action, detail, capture.as_deref()),
            _ if event.kind == TraceKind::Subagent && event.agent_id.is_none() => {
                self.helpers = self.helpers.saturating_add(1);
            }
            _ => {}
        }
    }

    fn edited(&mut self, path: &str, added: u32, removed: u32) {
        if let Some(known) = self.changes.iter_mut().find(|known| known.path == path) {
            known.added = known.added.saturating_add(added);
            known.removed = known.removed.saturating_add(removed);
        } else if self.changes.len() < MOST {
            self.changes.push(ProvenChange {
                path: path.to_owned(),
                added,
                removed,
            });
        }
    }

    fn looked(&mut self, action: &str, detail: &str, picture: Option<&str>) {
        let passed = match action {
            "check_passed" => Some(true),
            "check_failed" => Some(false),
            _ if picture.is_some() => None,
            _ => return,
        };
        if self.seen.len() < MOST {
            self.seen.push(SeenOnDevice {
                what: short(detail),
                passed,
                picture: picture.map(str::to_owned),
            });
        }
    }

    pub fn says_something(&self) -> bool {
        !(self.changes.is_empty() && self.checks.is_empty() && self.seen.is_empty())
    }

    pub fn is_proven(&self) -> bool {
        self.unproven().is_empty()
    }

    pub fn unproven(&self) -> Vec<String> {
        let mut open = Vec::new();
        let failed = self.checks.iter().filter(|check| !check.passed);
        open.extend(failed.map(|check| format!("The check {} fails", check.name)));
        let failed = self.seen.iter().filter(|seen| seen.passed == Some(false));
        open.extend(failed.map(|seen| format!("Seen to fail on the device: {}", seen.what)));
        if self.changes.is_empty() {
            return open;
        }
        let is_late = |check: &&ProvenCheck| {
            check.passed && self.changed_at.is_none_or(|changed| check.at >= changed)
        };
        let checked = self.checks.iter().chain(&self.ran).any(|it| is_late(&it));
        if !checked && open.is_empty() {
            open.push("No check has passed since the last change".to_owned());
        }
        let on_a_screen = |change: &&ProvenChange| {
            let ending = change.path.rsplit('.').next().unwrap_or_default();
            SCREENS.contains(&ending)
        };
        let shown = self.changes.iter().filter(on_a_screen).count();
        if shown > 0 && !self.seen.iter().any(|seen| seen.passed == Some(true)) {
            open.push("Files of a screen changed, and nobody looked at it on a device".to_owned());
        }
        open
    }

    pub fn markdown(&self) -> String {
        let mut text = format!("# {}\n\n", short(&self.asked));
        let minutes = (self.ended_at - self.began_at).num_seconds().max(0);
        let _ = writeln!(
            text,
            "{}, {} min {} s{}",
            self.began_at.format("%Y-%m-%d %H:%M UTC"),
            minutes / 60,
            minutes % 60,
            match self.helpers {
                0 => String::new(),
                1 => ", 1 subagent".to_owned(),
                many => format!(", {many} subagents"),
            }
        );
        if let Some(said) = &self.said {
            let _ = writeln!(text, "\n> {}", short(said));
        }
        section(&mut text, "Changed", &self.changes, |change| {
            format!("`{}` +{} −{}", change.path, change.added, change.removed)
        });
        section(&mut text, "Checks of the project", &self.checks, |check| {
            format!(
                "{}: `{}` {}",
                check.name,
                check.command,
                verdict(check.passed)
            )
        });
        section(&mut text, "Run by the agent", &self.ran, |check| {
            format!("`{}` {}", check.command, verdict(check.passed))
        });
        section(&mut text, "Seen on a device", &self.seen, |seen| {
            let picture = seen.picture.as_ref();
            let picture =
                picture.map_or_else(String::new, |file| format!(" ([picture](<{file}>))"));
            let passed = seen.passed.map_or("", |passed| verdict(passed));
            format!("{} {passed}{picture}", seen.what)
        });
        section(&mut text, "Not proven", &self.unproven(), String::clone);
        text
    }

    pub fn ends(&mut self, said: Option<String>) {
        self.said = said;
        self.ended_at = self.ended_at.max(time::now());
    }
}

fn verdict(passed: bool) -> &'static str {
    if passed { "passed" } else { "failed" }
}

fn section<T>(text: &mut String, title: &str, items: &[T], line: impl Fn(&T) -> String) {
    if items.is_empty() {
        return;
    }
    let _ = writeln!(text, "\n## {title}\n");
    for item in items {
        let _ = writeln!(text, "- {}", line(item).trim_end());
    }
}
