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
}

impl DetailLine {
    fn new(text: &str, tone: LineTone) -> Self {
        Self {
            text: text.replace('\t', TAB),
            tone,
        }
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
    diff.lines().map(|line| {
        let tone = if line.starts_with("+++") || line.starts_with("---") || line.starts_with("@@") {
            LineTone::Quiet
        } else if line.starts_with('+') {
            LineTone::Added
        } else if line.starts_with('-') {
            LineTone::Removed
        } else {
            LineTone::Plain
        };
        DetailLine::new(line, tone)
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
