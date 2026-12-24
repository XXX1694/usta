mod digest;
mod running;
#[cfg(unix)]
mod state;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::io::AsyncReadExt;
use tokio::process::Command;

use crate::config::{Check, Gates};
use digest::digest;
pub use running::stop_all;
use running::{Group, stopped};
#[cfg(unix)]
pub use state::FilesState;

const KEPT_OUTPUT: usize = 128 * 1024;
const TOLD_PER_CHECK: usize = 3 * 1024;
const TOLD_IN_ALL: usize = 8 * 1024;
const MARKER: &str = "usta-check-begins";
const COMMAND_VARIABLE: &str = "USTA_CHECK";
const DRAIN: Duration = Duration::from_millis(300);
const DROPPED: &str = "[earlier output dropped]\n";
const INTRODUCTION: &str = "The project's checks failed. Fix what they report, then finish again.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed(Option<i32>),
    TimedOut,
    Skipped,
    Unstartable(String),
}

impl Outcome {
    pub fn passed(&self) -> bool {
        *self == Outcome::Passed
    }

    pub fn label(&self) -> String {
        match self {
            Outcome::Passed => "passed".to_owned(),
            Outcome::Failed(Some(code)) => format!("exit code {code}"),
            Outcome::Failed(None) => "stopped by a signal".to_owned(),
            Outcome::TimedOut => "ran out of time".to_owned(),
            Outcome::Skipped => "not run, the time ran out".to_owned(),
            Outcome::Unstartable(reason) => format!("could not start: {reason}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    pub check: Check,
    pub outcome: Outcome,
    pub output: String,
    pub took: Duration,
}

impl Checked {
    fn keep(&self, logs: &Path) -> Option<PathBuf> {
        let name: String = self
            .check
            .name
            .chars()
            .map(|sign| if sign.is_alphanumeric() { sign } else { '-' })
            .collect();
        let log = logs.join(format!("{name}.log"));
        fs::create_dir_all(logs).ok()?;
        fs::write(&log, &self.output).ok()?;
        Some(log)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Started(Check),
    Finished(Checked),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub checked: Vec<Checked>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.checked.iter().all(|checked| checked.outcome.passed())
    }

    pub fn failures(&self) -> impl Iterator<Item = &Checked> {
        self.checked
            .iter()
            .filter(|checked| !checked.outcome.passed())
    }

    pub fn for_agent(&self) -> Option<String> {
        self.for_agent_keeping(None)
    }

    pub fn for_agent_keeping(&self, logs: Option<&Path>) -> Option<String> {
        let fixable =
            |checked: &Checked| matches!(checked.outcome, Outcome::Failed(_) | Outcome::TimedOut);
        if !self.failures().any(fixable) {
            return None;
        }
        let mut told = String::from(INTRODUCTION);
        for checked in self.failures() {
            let left = TOLD_IN_ALL.saturating_sub(told.len());
            let output = digest(&checked.output, TOLD_PER_CHECK.min(left));
            let kept = logs
                .filter(|_| !output.is_whole)
                .and_then(|logs| checked.keep(logs))
                .map(|log| format!(", the whole output is in {}", log.display()))
                .unwrap_or_default();
            told.push_str(&format!(
                "\n\n$ {}\n{}{kept}\n{}",
                checked.check.run,
                checked.outcome.label(),
                output.text
            ));
        }
        Some(told.trim_end().to_owned())
    }
}

pub async fn run(
    shell: &str,
    folder: &Path,
    gates: &Gates,
    mut progress: impl FnMut(Progress),
) -> Report {
    let deadline = Instant::now() + Duration::from_secs(gates.timeout_seconds);
    let mut report = Report::default();
    let mut out_of_time = false;
    for check in &gates.checks {
        let checked = if out_of_time {
            Checked {
                check: check.clone(),
                outcome: Outcome::Skipped,
                output: String::new(),
                took: Duration::ZERO,
            }
        } else {
            progress(Progress::Started(check.clone()));
            one(shell, folder, check, deadline).await
        };
        if stopped() {
            std::future::pending::<()>().await;
        }
        out_of_time |= checked.outcome == Outcome::TimedOut;
        progress(Progress::Finished(checked.clone()));
        report.checked.push(checked);
    }
    report
}

async fn one(shell: &str, folder: &Path, check: &Check, deadline: Instant) -> Checked {
    let started = Instant::now();
    let done = |outcome: Outcome, output: String| Checked {
        check: check.clone(),
        outcome,
        output,
        took: started.elapsed(),
    };
    let mut command = Command::new(shell);
    command
        .args(["-l", "-i", "-c", &through_sh()])
        .current_dir(folder)
        .env(COMMAND_VARIABLE, &check.run)
        .env("CI", "true")
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(unix)]
    own_session(&mut command);
    let (mut child, group) = match Group::spawn(&mut command) {
        Some(Ok(spawned)) => spawned,
        Some(Err(error)) => {
            return done(Outcome::Unstartable(error.to_string()), String::new());
        }
        None => return done(Outcome::Skipped, String::new()),
    };
    let Some(mut stdout) = child.stdout.take() else {
        return done(
            Outcome::Unstartable("the shell gave no output to read".to_owned()),
            String::new(),
        );
    };

    let mut tail = Tail::default();
    let mut buffer = [0_u8; 8192];
    let mut limit = tokio::time::Instant::from_std(deadline);
    let mut exit = None;
    let mut reading = true;
    while reading || exit.is_none() {
        tokio::select! {
            read = stdout.read(&mut buffer), if reading => match read {
                Ok(0) | Err(_) => reading = false,
                Ok(count) => tail.push(&buffer[..count]),
            },
            status = child.wait(), if exit.is_none() => {
                exit = Some(status);
                limit = limit.min(tokio::time::Instant::now() + DRAIN);
            }
            () = tokio::time::sleep_until(limit) => break,
        }
    }
    drop(group);
    let output = tail.text();
    match exit {
        Some(Ok(status)) if status.success() => done(Outcome::Passed, output),
        Some(Ok(status)) => done(Outcome::Failed(status.code()), output),
        Some(Err(error)) => done(Outcome::Unstartable(error.to_string()), output),
        None => done(Outcome::TimedOut, output),
    }
}

#[cfg(unix)]
fn own_session(command: &mut Command) {
    ade_core::ready_to_fork();
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

fn through_sh() -> String {
    format!(
        "exec /bin/sh -c 'printf \"\\n%s\\n\" {MARKER}; exec 2>&1; eval \"${COMMAND_VARIABLE}\"'"
    )
}

#[derive(Default)]
struct Tail {
    bytes: Vec<u8>,
    dropped: bool,
}

impl Tail {
    fn push(&mut self, more: &[u8]) {
        self.bytes.extend_from_slice(more);
        if self.bytes.len() > KEPT_OUTPUT * 2 {
            let extra = self.bytes.len() - KEPT_OUTPUT;
            self.bytes.drain(..extra);
            self.dropped = true;
        }
    }

    fn text(mut self) -> String {
        if self.bytes.len() > KEPT_OUTPUT {
            let extra = self.bytes.len() - KEPT_OUTPUT;
            self.bytes.drain(..extra);
            self.dropped = true;
        }
        let text = String::from_utf8_lossy(&self.bytes);
        let marker = format!("\n{MARKER}\n");
        let said = match text.find(&marker) {
            Some(at) => &text[at + marker.len()..],
            None => &text,
        };
        let said = plain(said);
        if self.dropped {
            format!("{DROPPED}{said}")
        } else {
            said
        }
    }
}

pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(next) = chars.next() {
        match next {
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    for inside in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&inside) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(inside) = chars.next() {
                        let ended = inside == '\u{7}'
                            || (inside == '\u{1b}' && chars.next_if_eq(&'\\').is_some());
                        if ended {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\r' => {
                if chars.peek() != Some(&'\n') {
                    out.push('\n');
                }
            }
            other => out.push(other),
        }
    }
    out
}

fn beginning(text: &str, limit: usize) -> &str {
    let mut to = limit.min(text.len());
    while !text.is_char_boundary(to) {
        to -= 1;
    }
    &text[..to]
}

pub fn ending(text: &str, limit: usize) -> &str {
    if text.len() <= limit {
        return text;
    }
    let mut from = text.len() - limit;
    while !text.is_char_boundary(from) {
        from += 1;
    }
    match text[from..].find('\n') {
        Some(line) => &text[from + line + 1..],
        None => &text[from..],
    }
}
