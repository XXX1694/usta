use ade_core::timeline::target_of;
use ade_core::{TraceEvent, TracePayload};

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
}

impl DetailLine {
    pub fn new(text: &str, tone: LineTone) -> Self {
        Self {
            text: text.replace('\t', TAB),
            tone,
            old: None,
            new: None,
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

pub fn has_detail(event: &TraceEvent) -> bool {
    !event_detail(event, 1).is_empty()
}

pub fn event_detail(event: &TraceEvent, limit: usize) -> Vec<DetailLine> {
    let mut lines = Vec::new();
    match &event.payload {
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
                lines.push(quiet(&format!("exit {code}")));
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
            lines.push(quiet(&format!("{platform} · {action}")));
            lines.extend(plain(detail));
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

pub fn clip(mut lines: Vec<DetailLine>, limit: usize) -> Vec<DetailLine> {
    if lines.len() > limit {
        let kept = limit.saturating_sub(1);
        let hidden = lines.len() - kept;
        lines.truncate(kept);
        lines.push(quiet(&format!("… {hidden} more lines")));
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

pub fn last_line(output: &str) -> Option<String> {
    output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .filter(|line| line.chars().count() <= NOTE_LIMIT)
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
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
