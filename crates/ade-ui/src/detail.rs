use std::ops::Range;

use ade_core::timeline::target_of;
use ade_core::{Delivery, ToolStatus, TraceEvent, TracePayload, deeds};
use ade_words as say;

const TAB: &str = "    ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineTone {
    Plain,
    Quiet,
    Added,
    Removed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailLine {
    pub text: String,
    pub tone: LineTone,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub found: Vec<(Range<usize>, bool)>,
}

impl DetailLine {
    pub fn new(text: &str, tone: LineTone) -> Self {
        Self {
            text: text.replace('\t', TAB),
            tone,
            old: None,
            new: None,
            found: Vec::new(),
        }
    }

    fn numbered(mut self, old: Option<u32>, new: Option<u32>) -> Self {
        self.old = old;
        self.new = new;
        self
    }

    pub fn is_numbered(&self) -> bool {
        self.old.is_some() || self.new.is_some()
    }
}

#[derive(Clone, Copy, Default)]
struct Counter {
    old: Option<u32>,
    new: Option<u32>,
}

impl Counter {
    fn start(header: &str) -> Self {
        let mut parts = header.split_whitespace().skip(1);
        let first = |part: Option<&str>, sign: char| {
            part.and_then(|part| part.strip_prefix(sign))
                .and_then(|part| part.split(',').next())
                .and_then(|line| line.parse().ok())
        };
        Self {
            old: first(parts.next(), '-'),
            new: first(parts.next(), '+'),
        }
    }

    fn is_before_hunks(self) -> bool {
        self.old.is_none() && self.new.is_none()
    }

    fn take(&mut self, old: bool, new: bool) -> (Option<u32>, Option<u32>) {
        let step = |line: &mut Option<u32>, taken: bool| {
            let at = line.filter(|_| taken);
            if taken {
                *line = line.map(|line| line + 1);
            }
            at
        };
        (step(&mut self.old, old), step(&mut self.new, new))
    }
}

fn says_something(text: &str) -> bool {
    text.contains(|letter: char| !letter.is_whitespace())
}

pub fn has_detail(event: &TraceEvent) -> bool {
    match &event.payload {
        TracePayload::Tool {
            tool,
            output,
            status,
            ..
        } if deeds::of(tool).is_some() => {
            *status == ToolStatus::Failed && output.as_deref().is_some_and(says_something)
        }
        TracePayload::Tool { output, .. } => {
            target_of(event).is_some() || output.as_deref().is_some_and(says_something)
        }
        TracePayload::Text { text } | TracePayload::Letter { text, .. } => {
            says_something(text) && *text != event.summary
        }
        TracePayload::FileEdit { .. }
        | TracePayload::Command { .. }
        | TracePayload::Gate { .. }
        | TracePayload::Device { .. }
        | TracePayload::Json { .. } => true,
        _ => false,
    }
}

pub fn event_detail(event: &TraceEvent, limit: usize) -> Vec<DetailLine> {
    let mut lines = Vec::new();
    match &event.payload {
        TracePayload::Tool { tool, output, .. } if deeds::of(tool).is_some() => {
            let failed = output.iter().filter(|_| has_detail(event));
            lines.extend(failed.flat_map(|output| plain(output)));
        }
        TracePayload::Tool { output, .. } => {
            lines.extend(target_of(event).map(quiet));
            lines.extend(output.iter().flat_map(|output| plain(output)));
        }
        TracePayload::FileEdit { path, diff, .. } => {
            lines.push(quiet(path));
            lines.extend(diff_lines(diff));
        }
        TracePayload::Command {
            command,
            exit_code,
            output,
        } => {
            lines.push(quiet(&format!("$ {command}")));
            lines.extend(plain(output));
            if let Some(code) = exit_code.filter(|code| *code != 0) {
                lines.push(quiet(&say::window::exit_code(code)));
            }
        }
        TracePayload::Gate {
            command, output, ..
        } => {
            lines.push(quiet(&format!("$ {command}")));
            lines.extend(plain(output));
        }
        TracePayload::Device {
            platform,
            action,
            detail,
            ..
        } => {
            lines.push(quiet(&deeds::device(platform)));
            lines.extend(plain(&deeds::told_step(action, detail)));
        }
        TracePayload::Letter { text, delivery, .. } => {
            if let Delivery::Lost { why } = delivery {
                lines.push(quiet(why));
            }
            lines.extend(plain(text));
        }
        TracePayload::Text { text } if *text != event.summary => lines.extend(plain(text)),
        TracePayload::Json { value } => lines.extend(plain(&value.to_string())),
        _ => {}
    }
    clip(lines, limit)
}

pub fn diff_lines(diff: &str) -> impl Iterator<Item = DetailLine> + '_ {
    diff.lines().scan(Counter::default(), |counter, line| {
        if line.starts_with("@@") {
            *counter = Counter::start(line);
            return Some(DetailLine::new(line, LineTone::Quiet));
        }
        if counter.is_before_hunks() && (line.starts_with("+++ ") || line.starts_with("--- ")) {
            return Some(DetailLine::new(line, LineTone::Quiet));
        }
        let (tone, old, new) = match line.chars().next() {
            Some('+') => (LineTone::Added, false, true),
            Some('-') => (LineTone::Removed, true, false),
            Some(' ') => (LineTone::Plain, true, true),
            _ => (LineTone::Plain, false, false),
        };
        let (old, new) = counter.take(old, new);
        Some(DetailLine::new(line, tone).numbered(old, new))
    })
}

pub fn first_lines<'a>(diffs: impl Iterator<Item = &'a str>, limit: usize) -> Vec<DetailLine> {
    let (mut lines, mut whole) = (Vec::new(), 0);
    for diff in diffs {
        let left = limit.saturating_sub(lines.len());
        lines.extend(diff_lines(diff).take(left));
        whole += diff.lines().count();
    }
    cut(lines, whole, limit)
}

fn clip(lines: Vec<DetailLine>, limit: usize) -> Vec<DetailLine> {
    let whole = lines.len();
    cut(lines, whole, limit)
}

fn cut(mut lines: Vec<DetailLine>, whole: usize, limit: usize) -> Vec<DetailLine> {
    if whole > limit {
        let kept = limit.saturating_sub(1);
        let hidden = whole - kept;
        lines.truncate(kept);
        lines.push(quiet(&say::window::more_lines(hidden)));
    }
    lines
}

fn quiet(text: &str) -> DetailLine {
    DetailLine::new(text, LineTone::Quiet)
}

fn plain(text: &str) -> impl Iterator<Item = DetailLine> + '_ {
    text.trim_end()
        .lines()
        .map(|line| DetailLine::new(line, LineTone::Plain))
}

const NOTE_LIMIT: usize = 64;

const TROUBLE: [&str; 5] = ["error", "failed", "panicked", "✕", "✗"];
const NO_TROUBLE: [&str; 2] = ["0 failed", "0 errors"];

pub fn last_line(output: &str) -> Option<String> {
    note(output.lines().rev().find(|line| !line.trim().is_empty())?)
}

pub fn first_trouble(output: &str) -> Option<String> {
    let tells = |line: &&str| {
        let line = line.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| line.contains(word));
        has(&TROUBLE) && !has(&NO_TROUBLE)
    };
    let mut lines = output.lines();
    lines
        .find(tells)
        .and_then(note)
        .or_else(|| last_line(output))
}

fn note(line: &str) -> Option<String> {
    let line = line.trim();
    (line.chars().count() <= NOTE_LIMIT).then(|| line.to_owned())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use ade_core::{GateStatus, SessionId, Stage, TraceKind};

    use super::*;

    #[test]
    fn diff_lines_carry_their_old_and_new_numbers() {
        let lines: Vec<DetailLine> =
            diff_lines("--- a/x\n+++ b/x\n@@ -10,3 +10,3 @@\n keep\n-gone\n+came\n keep").collect();
        let numbers: Vec<(Option<u32>, Option<u32>)> =
            lines.iter().map(|line| (line.old, line.new)).collect();
        assert_eq!(
            numbers,
            [
                (None, None),
                (None, None),
                (None, None),
                (Some(10), Some(10)),
                (Some(11), None),
                (None, Some(11)),
                (Some(12), Some(12)),
            ]
        );
        assert!(!lines[0].is_numbered());
        assert!(lines[4].is_numbered());
    }

    fn told(payload: TracePayload) -> TraceEvent {
        let session = SessionId::new();
        TraceEvent::new(
            session,
            Stage::Direct,
            "claude",
            TraceKind::ToolCall,
            "Said",
        )
        .with_payload(payload)
    }

    fn tool(output: Option<&str>) -> TraceEvent {
        told(TracePayload::Tool {
            tool: "Read".to_owned(),
            input: serde_json::Value::Null,
            output: output.map(str::to_owned),
            status: ToolStatus::Completed,
        })
    }

    #[test]
    fn a_failed_check_names_its_first_trouble() {
        let log = "Compiling\nerror[E0382]: borrow of moved value\nerror: aborting";
        let named = first_trouble(log);
        assert_eq!(
            named.as_deref(),
            Some("error[E0382]: borrow of moved value")
        );
        let green = "12 passed, 0 failed\nDone in 3 s\n\n";
        assert_eq!(first_trouble(green).as_deref(), Some("Done in 3 s"));
        assert_eq!(first_trouble(&"error ".repeat(40)).as_deref(), None);
    }

    #[test]
    fn what_a_device_tool_tells_the_agent_stays_with_the_agent() {
        let started = |status, said: &str| {
            told(TracePayload::Tool {
                tool: "usta: device_start".to_owned(),
                input: serde_json::json!({ "device": "ios:6388779C" }),
                output: Some(said.to_owned()),
                status,
            })
        };
        let done = started(ToolStatus::Completed, "Started ios:6388779C.");
        assert!(!has_detail(&done) && event_detail(&done, 40).is_empty());
        let failed = started(ToolStatus::Failed, "It does not start.");
        assert!(has_detail(&failed));
        let lines = event_detail(&failed, 40);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "It does not start.");
    }

    #[test]
    fn a_row_opens_exactly_when_there_is_something_under_it() {
        let text = |text: &str| {
            told(TracePayload::Text {
                text: text.to_owned(),
            })
        };
        let events = [
            tool(None),
            tool(Some("")),
            tool(Some(" \n\t\u{a0}\n")),
            tool(Some("\n\na")),
            text("Said"),
            text("Said more"),
            text("  \n"),
            told(TracePayload::Json {
                value: serde_json::Value::Null,
            }),
            told(TracePayload::Command {
                command: String::new(),
                exit_code: None,
                output: String::new(),
            }),
            told(TracePayload::FileEdit {
                path: "a.rs".to_owned(),
                added: 0,
                removed: 0,
                diff: String::new(),
            }),
            told(TracePayload::Gate {
                check: "tests".to_owned(),
                command: "make".to_owned(),
                status: GateStatus::Passed,
                output: String::new(),
                ended: None,
            }),
            told(TracePayload::None),
        ];
        for event in events {
            let built = !event_detail(&event, 1).is_empty();
            assert_eq!(has_detail(&event), built, "{:?}", event.payload);
        }
    }

    #[test]
    fn asking_whether_there_is_more_does_not_read_a_long_output() {
        let cost = |event: &TraceEvent| {
            let once = || {
                let began = Instant::now();
                for _ in 0..200 {
                    assert!(std::hint::black_box(has_detail(std::hint::black_box(
                        event
                    ))));
                }
                began.elapsed()
            };
            (0..20).map(|_| once()).min().unwrap_or_default()
        };
        let short = cost(&tool(Some("one line")));
        let long = cost(&tool(Some(&"one line\n".repeat(10_000))));
        assert!(
            long < short * 50 + Duration::from_millis(1),
            "{long:?} against {short:?}"
        );
    }

    #[test]
    fn a_removed_line_that_starts_with_two_dashes_is_not_a_file_header() {
        let lines: Vec<DetailLine> =
            diff_lines("@@ -4,3 +4,2 @@\n one\n--- a comment\n+++i;\n two").collect();
        let shown: Vec<(LineTone, Option<u32>, Option<u32>)> = lines
            .iter()
            .map(|line| (line.tone, line.old, line.new))
            .collect();
        assert_eq!(
            shown,
            [
                (LineTone::Quiet, None, None),
                (LineTone::Plain, Some(4), Some(4)),
                (LineTone::Removed, Some(5), None),
                (LineTone::Added, None, Some(5)),
                (LineTone::Plain, Some(6), Some(6)),
            ]
        );
    }

    #[test]
    fn a_diff_without_a_hunk_header_has_no_numbers() {
        assert!(diff_lines("+added\n-removed").all(|line| !line.is_numbered()));
    }
}
