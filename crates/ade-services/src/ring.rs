use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Instant;

use ade_core::asked::is_plain;
use ade_core::plain;

use crate::faults::{Part, Trail};
use crate::groups::{Group, Groups};

const MOST_LINES: usize = 5_000;
const MOST_BYTES: usize = 4 * 1024 * 1024;
const LONGEST: usize = 4 * 1024;
const CUT: char = '…';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub number: u64,
    pub text: Arc<str>,
    pub part: Part,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    pub lines: Vec<Line>,
    pub skipped: u64,
    pub is_over: bool,
    pub groups: Vec<Group>,
}

impl Page {
    pub fn faults(&self) -> usize {
        let lines = self.lines.iter();
        lines.filter(|line| line.part == Part::Fault).count()
    }
}

#[derive(Debug, Default)]
pub struct Ring {
    lines: VecDeque<Line>,
    bytes: usize,
    begun: Vec<u8>,
    next: u64,
    shown: u64,
    skipped: u64,
    is_over: bool,
    trail: Trail,
    groups: Option<Groups>,
}

impl Ring {
    pub fn that_groups() -> Self {
        Self {
            groups: Some(Groups::default()),
            ..Self::default()
        }
    }

    pub fn push(&mut self, bytes: &[u8], now: Instant) {
        let mut parts = bytes.split(|byte| *byte == b'\n').peekable();
        while let Some(part) = parts.next() {
            let room = (LONGEST + 1).saturating_sub(self.begun.len());
            self.begun.extend_from_slice(&part[..part.len().min(room)]);
            if parts.peek().is_some() {
                self.line_ends(now);
            }
        }
    }

    pub fn ends(&mut self, now: Instant) {
        if !self.begun.is_empty() {
            self.line_ends(now);
        }
        if let Some(groups) = &mut self.groups {
            groups.is_told_whole();
        }
        self.is_over = true;
    }

    pub fn page(&mut self) -> Page {
        self.shown = self.next;
        Page {
            lines: self.lines.iter().cloned().collect(),
            skipped: self.skipped,
            is_over: self.is_over,
            groups: self.groups.as_ref().map(Groups::told).unwrap_or_default(),
        }
    }

    fn line_ends(&mut self, now: Instant) {
        let told = String::from_utf8_lossy(&self.begun);
        let told = plain(told.trim_end_matches('\r'));
        self.begun.clear();
        let text = shortened(told.rsplit('\n').find(|part| !part.is_empty()));
        let part = self.trail.part(&text, now);
        self.bytes += text.len();
        let text: Arc<str> = text.into();
        if let Some(groups) = &mut self.groups {
            groups.hears(&text, part);
        }
        self.lines.push_back(Line {
            number: self.next,
            text,
            part,
        });
        self.next += 1;
        while self.lines.len() > MOST_LINES || self.bytes > MOST_BYTES {
            let Some(gone) = self.lines.pop_front() else {
                break;
            };
            self.bytes -= gone.text.len();
            self.skipped += u64::from(gone.number >= self.shown);
        }
    }
}

fn shortened(line: Option<&str>) -> String {
    let line = line.unwrap_or_default();
    let mut to = LONGEST.min(line.len());
    while !line.is_char_boundary(to) {
        to -= 1;
    }
    let mut text: String = line[..to]
        .chars()
        .filter(|letter| *letter != '\n' && is_plain(*letter))
        .collect();
    if to < line.len() {
        text.push(CUT);
    }
    text
}
