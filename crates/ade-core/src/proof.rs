mod check;
mod counted;
mod joined;
mod page;
mod place;
mod ran;
mod reach;
mod request;
mod standing;
mod told;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub use check::{Ended, ProvenCheck};
pub use page::is_of_a_screen;
pub use request::Stood;
pub use standing::names_all_the_tests;
pub use told::{Evidence, Tone, WhichChecks};

use place::Place;

use crate::ids::SessionId;
use crate::session::GateStatus;
use crate::time;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const MOST: usize = 200;
const LINE: usize = 240;
const REFUSED: &str = "Not allowed";
const NO_SUCH_PROGRAM: i32 = 127;
const NOT_FOUND: &str = "command not found";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    #[serde(skip)]
    pub is_committed: bool,
    #[serde(skip)]
    place: Place,
}

pub fn leaves_the_proof_as_it_was(command: &TraceEvent) -> bool {
    let TracePayload::Command {
        command,
        exit_code,
        output,
    } = &command.payload
    else {
        return false;
    };
    if output == REFUSED {
        return true;
    }
    let has_passed = *exit_code == Some(0);
    let reading = ran::read(command, Some(has_passed), &Place::default());
    !reading.may_change && (has_passed || reading.checks.is_empty())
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
    let is_the_same = |known: &ProvenCheck| {
        known.command == check.command && known.name == check.name && known.suites == check.suites
    };
    checks.retain(|known| !is_the_same(known));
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
            head: None,
            is_committed: false,
            place: Place::default(),
        }
    }

    #[must_use]
    pub fn works_in(mut self, folder: &Path, stands: Option<PathBuf>) -> Self {
        self.place = Place::at(folder.to_path_buf());
        if let Some(stands) = stands {
            self.place.goes(stands);
        }
        self
    }

    pub fn stands_in(&self) -> &Path {
        &self.place.stands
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
                status,
                output,
                ended,
            } if ended.is_some() || matches!(status, GateStatus::Passed | GateStatus::Failed) => {
                let mut heard = self.check_heard(event.started_at, at);
                heard.name.clone_from(check);
                heard.command.clone_from(command);
                heard.passed = *status == GateStatus::Passed;
                heard.ended.clone_from(ended);
                heard.is_from_earlier =
                    *output == ProvenCheck::not_run_again(check) && !self.has_run(&heard);
                let place = Place::at(self.place.root.clone());
                if let Some(known) = ran::of_the_project(command, &place) {
                    heard.reaches(&known);
                    heard.counts(output, known.runs_tests);
                }
                latest(&mut self.checks, heard);
            }
            TracePayload::Command {
                command,
                exit_code,
                output,
            } if output != REFUSED => {
                let is_own = event.agent_id.is_none() && event.parent_id.is_none();
                let place = match is_own {
                    true => self.place.clone(),
                    false => Place::at(self.place.root.clone()),
                };
                let reading = ran::read(command, exit_code.map(|code| code == 0), &place);
                if let Some(stands) = reading.stands.clone().filter(|_| is_own) {
                    self.place.goes(stands);
                }
                self.commanded(reading, (*exit_code, output), event.started_at, at);
            }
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

    pub fn is_written_by_its_checks(
        &self,
        at: DateTime<Utc>,
        came_at: Option<DateTime<Utc>>,
    ) -> bool {
        let is_fresh = |check: &&ProvenCheck| !check.is_outdated && !check.is_from_earlier;
        let fresh = || self.checks.iter().filter(is_fresh);
        let began = fresh().map(|check| check.started_at).min();
        let is_new = came_at
            .zip(began)
            .is_some_and(|(came, began)| began <= came);
        let ran_then = |check: &&ProvenCheck| check.started_at <= at && at <= check.at;
        let mut then = fresh().filter(ran_then);
        !self.shared && then.any(|check| is_new || check.may_write())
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
            ended: None,
            at,
            started_at,
            is_outdated: self.is_outdated(started_at),
            is_from_earlier: false,
            suites: Vec::new(),
            is_part: false,
        }
    }

    fn has_run(&self, check: &ProvenCheck) -> bool {
        self.checks.iter().any(|known| {
            !known.is_from_earlier && known.name == check.name && known.command == check.command
        })
    }

    fn commanded(
        &mut self,
        reading: ran::Reading,
        (exit_code, output): (Option<i32>, &str),
        started_at: DateTime<Utc>,
        at: DateTime<Utc>,
    ) {
        let heard = self.check_heard(started_at, at);
        if reading.may_change {
            self.may_have_changed(at);
        }
        if !reading.checks.is_empty() {
            let suites: Vec<&String> = reading.checks.iter().flat_map(|it| &it.suites).collect();
            let is_the_whole = |known: &ProvenCheck| {
                known.command == reading.whole && known.suites.iter().eq(suites.iter().copied())
            };
            self.ran.retain(|known| !is_the_whole(known));
        }
        for known in reading.checks {
            let mut check = ProvenCheck {
                passed: exit_code == Some(0),
                is_outdated: heard.is_outdated || known.is_followed_by_a_change,
                ..heard.clone()
            };
            if exit_code == Some(NO_SUCH_PROGRAM) {
                check.ended = Some(Ended::NotStarted(NOT_FOUND.to_owned()));
            }
            check.reaches(&known);
            check.counts(output, known.runs_tests);
            check.command = known.command;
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

    pub fn ends(&mut self, said: Option<String>) {
        self.said = said;
        self.ended_at = self.ended_at.max(time::now());
        self.place = Place::default();
    }
}
