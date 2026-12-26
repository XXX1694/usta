use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::wish::Wish;

pub const ASKED_BYTES: usize = 64 * 1024;
pub const ASKED_LINES: usize = 1_500;

const HEAD_QUARTERS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AskedKind {
    Command,
    Input,
    Change,
    Plan,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    pub kind: AskedKind,
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tail: String,
    #[serde(default)]
    pub hidden: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub always: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lasting: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_terminal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wish: Option<Box<Wish>>,
    #[serde(skip)]
    unsaved: Option<Box<str>>,
}

impl Asked {
    pub fn new(kind: AskedKind, whole: &str) -> Self {
        let (head_end, tail_start) = kept(whole);
        let hidden = whole[head_end..tail_start].chars().count();
        let tail = match kind {
            AskedKind::Change => signed_tail(whole, tail_start),
            _ => whole[tail_start..].to_owned(),
        };
        Self {
            kind,
            text: whole[..head_end].to_owned(),
            tail,
            hidden: u64::try_from(hidden).unwrap_or(u64::MAX),
            path: None,
            notes: Vec::new(),
            always: Vec::new(),
            lasting: None,
            in_terminal: false,
            wish: None,
            unsaved: None,
        }
    }

    pub fn never_saving(mut self, whole: &str) -> Self {
        let Self {
            text, tail, hidden, ..
        } = Self::new(self.kind, whole);
        let shown = match hidden {
            0 => text,
            _ => format!("{text}\n… {hidden} characters are not shown …\n{tail}"),
        };
        self.unsaved = Some(shown.into());
        self
    }

    pub(crate) fn unsaved(&self) -> Option<&str> {
        self.unsaved.as_deref()
    }

    pub(crate) fn puts_back(&mut self, unsaved: String) {
        self.unsaved = Some(unsaved.into());
    }

    pub fn shown(&self) -> &str {
        self.unsaved.as_deref().unwrap_or(&self.text)
    }

    pub fn at(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn wishing(mut self, wish: Wish) -> Self {
        self.wish = Some(Box::new(wish));
        self
    }

    pub fn noting(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }
}

fn kept(whole: &str) -> (usize, usize) {
    let lines = whole.split_inclusive('\n').count();
    if whole.len() <= ASKED_BYTES && lines <= ASKED_LINES {
        return (whole.len(), whole.len());
    }
    let head_lines = ASKED_LINES / 4 * HEAD_QUARTERS;
    let tail_lines = ASKED_LINES - head_lines;
    let head_bytes = ASKED_BYTES / 4 * HEAD_QUARTERS;
    let tail_bytes = ASKED_BYTES - head_bytes;

    let by_lines: usize = whole
        .split_inclusive('\n')
        .take(head_lines)
        .map(str::len)
        .sum();
    let mut head_end = by_lines.min(head_bytes);
    while !whole.is_char_boundary(head_end) {
        head_end -= 1;
    }

    let by_lines: usize = whole
        .split_inclusive('\n')
        .rev()
        .take(tail_lines)
        .map(str::len)
        .sum();
    let mut tail_start = whole.len() - by_lines.min(tail_bytes);
    while !whole.is_char_boundary(tail_start) {
        tail_start += 1;
    }
    (head_end, tail_start.max(head_end))
}

fn signed_tail(whole: &str, tail_start: usize) -> String {
    let tail = &whole[tail_start..];
    let line_start = whole[..tail_start].rfind('\n').map_or(0, |at| at + 1);
    if line_start == tail_start || tail.is_empty() {
        return tail.to_owned();
    }
    let sign = whole[line_start..].chars().next().unwrap_or(' ');
    let mut signed = String::with_capacity(tail.len() + 1);
    signed.push(sign);
    signed.push_str(tail);
    signed
}

fn is_unseen(mark: char) -> bool {
    matches!(
        mark,
        '\u{80}'..='\u{9f}'
            | '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

pub fn is_plain(mark: char) -> bool {
    matches!(mark, '\n' | '\t') || !(mark.is_control() || is_unseen(mark))
}

pub fn revealed(text: &str) -> Cow<'_, str> {
    if text.chars().all(is_plain) {
        return Cow::Borrowed(text);
    }
    let mut shown = String::with_capacity(text.len());
    for mark in text.chars() {
        match mark {
            mark if is_plain(mark) => shown.push(mark),
            '\u{0}'..='\u{1f}' => {
                shown.extend(char::from_u32(0x2400 + u32::from(mark)));
            }
            '\u{7f}' => shown.push('\u{2421}'),
            other => shown.push_str(&format!("⟨U+{:04X}⟩", u32::from(other))),
        }
    }
    Cow::Owned(shown)
}
