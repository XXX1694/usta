use std::ops::Range;
use std::time::{Duration, Instant};

use similar::{Algorithm, DiffOp};

const CONTEXT: usize = 3;
pub(crate) const TIME_LIMIT: Duration = Duration::from_millis(1500);
const SECTION_CHARS: usize = 160;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineKind {
    Context,
    Removed,
    Added,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DiffLine {
    pub kind: LineKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
    pub missing_newline: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Hunk {
    pub old_start: u32,
    pub old_len: u32,
    pub new_start: u32,
    pub new_len: u32,
    pub section: Option<String>,
    pub lines: Vec<DiffLine>,
}

impl Hunk {
    pub fn header(&self) -> String {
        format!(
            "@@ -{} +{} @@",
            span(self.old_start, self.old_len),
            span(self.new_start, self.new_len)
        )
    }
}

pub(crate) fn hunks(old: &str, new: &str) -> Vec<Hunk> {
    let old_lines: Vec<&str> = old.split_inclusive('\n').collect();
    let new_lines: Vec<&str> = new.split_inclusive('\n').collect();
    let ops = similar::capture_diff_slices_deadline(
        Algorithm::Myers,
        &old_lines,
        &new_lines,
        Some(Instant::now() + TIME_LIMIT),
    );
    similar::group_diff_ops(ops, CONTEXT)
        .iter()
        .filter_map(|group| hunk(group, &old_lines, &new_lines))
        .collect()
}

fn hunk(group: &[DiffOp], old: &[&str], new: &[&str]) -> Option<Hunk> {
    let (first, last) = (group.first()?, group.last()?);
    let old_range = first.old_range().start..last.old_range().end;
    let new_range = first.new_range().start..last.new_range().end;
    let mut lines = Vec::new();
    for op in group {
        let (before, after) = (op.old_range(), op.new_range());
        if matches!(op, DiffOp::Equal { .. }) {
            for (offset, raw) in old[before.clone()].iter().enumerate() {
                lines.push(line(
                    LineKind::Context,
                    Some(before.start + offset),
                    Some(after.start + offset),
                    raw,
                ));
            }
            continue;
        }
        for (offset, raw) in old[before.clone()].iter().enumerate() {
            lines.push(line(
                LineKind::Removed,
                Some(before.start + offset),
                None,
                raw,
            ));
        }
        for (offset, raw) in new[after.clone()].iter().enumerate() {
            lines.push(line(LineKind::Added, None, Some(after.start + offset), raw));
        }
    }
    Some(Hunk {
        old_start: start(&old_range),
        old_len: number(old_range.len()),
        new_start: start(&new_range),
        new_len: number(new_range.len()),
        section: section(&old[..old_range.start]),
        lines,
    })
}

fn section(before: &[&str]) -> Option<String> {
    before
        .iter()
        .rev()
        .map(|line| line.trim_end())
        .find(|line| opens_a_section(line))
        .map(|line| line.chars().take(SECTION_CHARS).collect())
}

fn opens_a_section(line: &str) -> bool {
    line.starts_with(|first: char| first.is_alphabetic() || first == '_' || first == '$')
        && !line.ends_with([';', ','])
}

fn line(kind: LineKind, old: Option<usize>, new: Option<usize>, raw: &str) -> DiffLine {
    let (text, missing_newline) = match raw.strip_suffix('\n') {
        Some(text) => (text, false),
        None => (raw, true),
    };
    DiffLine {
        kind,
        old_line: old.map(|index| number(index + 1)),
        new_line: new.map(|index| number(index + 1)),
        text: text.to_owned(),
        missing_newline,
    }
}

fn start(range: &Range<usize>) -> u32 {
    if range.is_empty() {
        number(range.start)
    } else {
        number(range.start + 1)
    }
}

fn span(start: u32, len: u32) -> String {
    if len == 1 {
        start.to_string()
    } else {
        format!("{start},{len}")
    }
}

fn number(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
