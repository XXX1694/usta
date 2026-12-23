mod ran;
mod shell;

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
const MOST: usize = 200;
const LINE: usize = 240;
const REFUSED: &str = "Not allowed";
const NOT_RUN_AGAIN: &str = "not run again, no file changed since it passed";
const SHARED: &str =
    "Another session worked in this folder at the same time, its changes may be counted here";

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
    #[serde(default)]
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub is_outdated: bool,
    #[serde(default)]
    pub is_from_earlier: bool,
}

impl ProvenCheck {
    pub fn not_run_again(name: &str) -> String {
        format!("{name}: {NOT_RUN_AGAIN}")
    }

    fn holds(&self) -> bool {
        self.passed && !self.is_outdated
    }

    fn verdict(&self) -> String {
        let when = match (self.passed, self.is_from_earlier, self.is_outdated) {
            (true, true, _) => " earlier, not run again",
            (true, false, true) => ", and something changed after it",
            _ => "",
        };
        format!("{}{when}", verdict(self.passed))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenOnDevice {
    pub what: String,
    pub passed: Option<bool>,
    pub picture: Option<String>,
    #[serde(default)]
    pub at: DateTime<Utc>,
    #[serde(default)]
    pub is_outdated: bool,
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
    #[serde(default)]
    pub shared: bool,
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
    keep(checks, check, |known| !known.passed);
}

fn keep<T>(kept: &mut Vec<T>, item: T, stays: impl Fn(&T) -> bool) {
    if kept.len() >= MOST {
        let oldest = kept.iter().position(|known| !stays(known));
        kept.remove(oldest.unwrap_or_default());
    }
    kept.push(item);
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
            shared: false,
        }
    }

    pub fn hear(&mut self, event: &TraceEvent) {
        let Some(at) = event.finished_at else {
            return;
        };
        self.ended_at = self.ended_at.max(at);
        match &event.payload {
            TracePayload::FileEdit {
                path,
                added,
                removed,
                ..
            } => {
                self.may_have_changed(at);
                self.edited(path, *added, *removed);
            }
            TracePayload::Gate {
                check,
                command,
                status: status @ (GateStatus::Passed | GateStatus::Failed),
                output,
            } => {
                let mut heard = self.check_heard(event.started_at, at);
                heard.name.clone_from(check);
                heard.command.clone_from(command);
                heard.passed = *status == GateStatus::Passed;
                heard.is_from_earlier =
                    *output == ProvenCheck::not_run_again(check) && !self.has_run(&heard);
                latest(&mut self.checks, heard);
            }
            TracePayload::Command {
                command,
                exit_code,
                output,
            } if output != REFUSED => self.commanded(command, *exit_code, event.started_at, at),
            TracePayload::Device {
                action,
                detail,
                capture,
                ..
            } => self.looked(action, detail, capture.as_deref(), event.started_at),
            _ if event.kind == TraceKind::Subagent && event.agent_id.is_none() => {
                self.helpers = self.helpers.saturating_add(1);
            }
            _ => {}
        }
    }

    fn is_outdated(&self, at: DateTime<Utc>) -> bool {
        self.changed_at.is_some_and(|changed| at < changed)
    }

    pub fn may_have_changed(&mut self, at: DateTime<Utc>) {
        self.changed_at = self.changed_at.max(Some(at));
        for check in self.checks.iter_mut().chain(&mut self.ran) {
            check.is_outdated |= check.started_at < at;
        }
        for seen in &mut self.seen {
            seen.is_outdated |= seen.at < at;
        }
    }

    fn check_heard(&self, started_at: DateTime<Utc>, at: DateTime<Utc>) -> ProvenCheck {
        ProvenCheck {
            name: String::new(),
            command: String::new(),
            passed: false,
            at,
            started_at,
            is_outdated: self.is_outdated(started_at),
            is_from_earlier: false,
        }
    }

    fn has_run(&self, check: &ProvenCheck) -> bool {
        self.checks.iter().any(|known| {
            !known.is_from_earlier && known.name == check.name && known.command == check.command
        })
    }

    fn commanded(
        &mut self,
        command: &str,
        exit_code: Option<i32>,
        started_at: DateTime<Utc>,
        at: DateTime<Utc>,
    ) {
        let passed = exit_code.map(|code| code == 0);
        let reading = ran::read(command, passed);
        let heard = self.check_heard(started_at, at);
        if reading.may_change {
            self.may_have_changed(at);
        }
        if !reading.checks.is_empty() {
            self.ran.retain(|known| known.command != reading.whole);
        }
        for check in reading.checks {
            let check = ProvenCheck {
                command: check.command,
                passed: passed == Some(true),
                is_outdated: heard.is_outdated || check.is_followed_by_a_change,
                ..heard.clone()
            };
            latest(&mut self.ran, check);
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

    fn looked(&mut self, action: &str, detail: &str, picture: Option<&str>, at: DateTime<Utc>) {
        let passed = match action {
            "check_passed" => Some(true),
            "check_failed" => Some(false),
            _ if picture.is_some() => None,
            _ => return,
        };
        let seen = SeenOnDevice {
            what: short(detail),
            passed,
            picture: picture.map(str::to_owned),
            at,
            is_outdated: self.is_outdated(at),
        };
        keep(&mut self.seen, seen, |known| known.passed == Some(false));
    }

    pub fn says_something(&self) -> bool {
        let has_run = self.checks.iter().any(|check| !check.is_from_earlier);
        has_run || !(self.changes.is_empty() && self.seen.is_empty())
    }

    pub fn is_proven(&self) -> bool {
        self.unproven().is_empty()
    }

    pub fn unproven(&self) -> Vec<String> {
        let mut open = Vec::new();
        let failed = self.checks.iter().filter(|check| !check.passed);
        open.extend(failed.map(|check| format!("The check {} fails", check.name)));
        let failed = self.ran.iter().filter(|check| !check.passed);
        open.extend(failed.map(|check| format!("`{}` failed", short(&check.command))));
        let failed = self.seen.iter().filter(|seen| seen.passed == Some(false));
        open.extend(failed.map(|seen| format!("Seen to fail on the device: {}", seen.what)));
        if self.changes.is_empty() {
            return open;
        }
        let checked = self.checks.iter().chain(&self.ran).any(ProvenCheck::holds);
        if !checked && open.is_empty() {
            open.push("No check has passed since the last change".to_owned());
        }
        let on_a_screen = |change: &&ProvenChange| {
            let ending = change.path.rsplit('.').next().unwrap_or_default();
            SCREENS.contains(&ending)
        };
        let shown = self.changes.iter().filter(on_a_screen).count();
        let was_seen = |seen: &SeenOnDevice| seen.passed == Some(true) && !seen.is_outdated;
        if shown > 0 && !self.seen.iter().any(was_seen) {
            let unseen = "Files of a screen changed, and nobody has looked at it on a device since";
            open.push(unseen.to_owned());
        }
        if self.shared {
            open.push(SHARED.to_owned());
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
            format!("{}: `{}` {}", check.name, check.command, check.verdict())
        });
        section(&mut text, "Run by the agent", &self.ran, |check| {
            format!("`{}` {}", short(&check.command), check.verdict())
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
