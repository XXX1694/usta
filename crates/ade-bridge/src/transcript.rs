mod ends;
mod goal;

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;

use crate::paste::without_paste_marks;
use crate::phone::as_a_link;
use crate::report::is_a_note;
use crate::status::Usage;

pub use ends::answer_before;
pub use goal::GoalNews;

const PIECE: usize = 256 * 1024;
const LONGEST_LINE: usize = 4 * 1024 * 1024;
const AT_ONCE: u64 = 8 * 1024 * 1024;
const QUEUED: &str = "queue-operation";
const ENQUEUED: &str = "enqueue";
const BRIDGE: &str = "bridge_status";
const WANTED: [&[u8]; 5] = [
    b"\"assistant\"",
    b"\"ai-title\"",
    b"<task-notification>",
    BRIDGE.as_bytes(),
    goal::GOAL.as_bytes(),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Title(String),
    Text(String),
    Usage { used_tokens: u64 },
    Note(String),
    Phone(String, Option<DateTime<Utc>>),
    Goal(GoalNews),
}

#[derive(Debug)]
pub struct Tail {
    path: PathBuf,
    offset: u64,
    partial: Vec<u8>,
    too_long: bool,
    skip_existing: bool,
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(rename = "aiTitle", default)]
    title: Option<String>,
    #[serde(rename = "isSidechain", default)]
    sidechain: Option<bool>,
    #[serde(rename = "isApiErrorMessage", default)]
    failure: Option<bool>,
    #[serde(default)]
    message: Option<Message>,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    content: Value,
    #[serde(default)]
    subtype: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    attachment: Value,
    #[serde(default)]
    timestamp: Value,
    #[serde(default)]
    version: Value,
}

#[derive(Deserialize)]
struct Message {
    #[serde(default)]
    content: Value,
    #[serde(default)]
    usage: Value,
}

impl Tail {
    pub fn from_start(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            offset: 0,
            partial: Vec::new(),
            too_long: false,
            skip_existing: false,
        }
    }

    pub fn from_end(path: impl Into<PathBuf>) -> Self {
        Self {
            skip_existing: true,
            ..Self::from_start(path)
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn read(&mut self) -> io::Result<Vec<Entry>> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.skip_existing = false;
                return Ok(Vec::new());
            }
            Err(error) => return Err(error),
        };
        let length = file.metadata()?.len();
        if self.skip_existing {
            self.skip_existing = false;
            self.offset = length;
            return Ok(Vec::new());
        }
        if length < self.offset {
            self.offset = 0;
            self.partial.clear();
            self.too_long = false;
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut fresh = BufReader::with_capacity(PIECE, file).take(AT_ONCE);
        let mut found = Vec::new();
        while self.read_on(&mut fresh)? {
            if self.partial.ends_with(b"\n") {
                if !std::mem::take(&mut self.too_long) {
                    found.extend(entries(&self.partial));
                }
                self.partial.clear();
            } else if self.partial.len() >= LONGEST_LINE {
                self.too_long = true;
                self.partial.clear();
            }
        }
        self.partial.shrink_to_fit();
        Ok(found)
    }

    fn read_on(&mut self, fresh: &mut impl BufRead) -> io::Result<bool> {
        let room = u64::try_from(LONGEST_LINE - self.partial.len()).unwrap_or(0);
        let read = fresh.take(room).read_until(b'\n', &mut self.partial)?;
        self.offset += u64::try_from(read).unwrap_or(0);
        Ok(read > 0)
    }
}

fn mentions(line: &[u8], word: &[u8]) -> bool {
    line.windows(word.len()).any(|window| window == word)
}

fn squeezed(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

fn words_of_the_person(content: &Value) -> Option<String> {
    let blocks = || content.as_array().into_iter().flatten();
    let is_an_answer = blocks().any(|block| block["type"] == "tool_result");
    let texts = blocks().filter_map(|block| block["text"].as_str());
    match content.as_str() {
        Some(text) => Some(text.to_owned()),
        None if is_an_answer => None,
        None => Some(texts.collect::<Vec<_>>().join("\n")),
    }
}

fn says(line: &[u8], wanted: &str, since: DateTime<Utc>) -> bool {
    if !mentions(line, b"\"user\"") && !mentions(line, QUEUED.as_bytes()) {
        return false;
    }
    let Ok(told) = serde_json::from_slice::<Value>(line) else {
        return false;
    };
    let at = told["timestamp"].as_str().and_then(|at| at.parse().ok());
    let is_late_enough = at.is_none_or(|at: DateTime<Utc>| at >= since);
    let content = match told["type"].as_str() {
        Some("user") if told["isSidechain"] != true => &told["message"]["content"],
        Some(QUEUED) if told["operation"] == ENQUEUED => &told["content"],
        _ => return false,
    };
    let said = words_of_the_person(content).map(|said| without_paste_marks(&said));
    is_late_enough && said.is_some_and(|said| squeezed(&said) == wanted)
}

pub fn was_told(path: &Path, text: &str, since: DateTime<Utc>) -> io::Result<bool> {
    let mut file = match File::open(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        other => other?,
    };
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(AT_ONCE)))?;
    let wanted = squeezed(text);
    let mut lines = BufReader::with_capacity(PIECE, file);
    let mut line = Vec::new();
    while lines.read_until(b'\n', &mut line)? > 0 {
        if says(&line, &wanted, since) {
            return Ok(true);
        }
        line.clear();
    }
    Ok(false)
}

pub(crate) fn entries(line: &[u8]) -> Vec<Entry> {
    let is_wanted = |word: &&[u8]| mentions(line, word);
    if !WANTED.iter().any(is_wanted) {
        return Vec::new();
    }
    let Ok(line) = serde_json::from_slice::<Line>(line) else {
        return Vec::new();
    };
    match line.kind.as_str() {
        "ai-title" => line
            .title
            .filter(|title| !title.trim().is_empty())
            .map(Entry::Title)
            .into_iter()
            .collect(),
        "assistant" if line.sidechain != Some(true) && line.failure != Some(true) => {
            line.message.map(spoken).unwrap_or_default()
        }
        "system" if line.subtype.as_deref() == Some(BRIDGE) => {
            let link = line.url.as_deref().and_then(as_a_link);
            let at = line.timestamp.as_str().and_then(|at| at.parse().ok());
            link.map(|link| Entry::Phone(link.to_owned(), at))
                .into_iter()
                .collect()
        }
        "attachment" if line.sidechain != Some(true) => {
            let (at, version) = (line.timestamp.as_str(), line.version.as_str());
            let news = goal::news(&line.attachment, at, version);
            news.map(Entry::Goal).into_iter().collect()
        }
        QUEUED if line.operation.as_deref() == Some(ENQUEUED) => {
            let note = line.content.as_str().filter(|text| is_a_note(text));
            note.map(|text| Entry::Note(text.to_owned()))
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    }
}

fn spoken(message: Message) -> Vec<Entry> {
    let mut found: Vec<Entry> = message
        .content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| Entry::Text(text.to_owned()))
        .collect();
    if let Ok(usage) = Usage::deserialize(&message.usage) {
        found.push(Entry::Usage {
            used_tokens: usage
                .input_tokens
                .saturating_add(usage.cache_creation_input_tokens)
                .saturating_add(usage.cache_read_input_tokens),
        });
    }
    found
}
