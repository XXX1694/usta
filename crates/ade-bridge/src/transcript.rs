use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::status::Usage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Title(String),
    Text(String),
    Usage { used_tokens: u64 },
}

#[derive(Debug)]
pub struct Tail {
    path: PathBuf,
    offset: u64,
    partial: Vec<u8>,
    skip_existing: bool,
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(rename = "aiTitle", default)]
    title: Option<String>,
    #[serde(rename = "isSidechain", default)]
    sidechain: bool,
    #[serde(rename = "isApiErrorMessage", default)]
    failure: bool,
    #[serde(default)]
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    #[serde(default)]
    content: Value,
    #[serde(default)]
    usage: Option<Usage>,
}

impl Tail {
    pub fn from_start(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            offset: 0,
            partial: Vec::new(),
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
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut fresh = Vec::new();
        let read = file.read_to_end(&mut fresh)?;
        self.offset += u64::try_from(read).unwrap_or(0);
        let mut bytes = std::mem::take(&mut self.partial);
        bytes.extend_from_slice(&fresh);
        let complete = bytes
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |at| at + 1);
        self.partial = bytes.split_off(complete);
        Ok(bytes
            .split(|byte| *byte == b'\n')
            .flat_map(entries)
            .collect())
    }
}

fn mentions(line: &[u8], word: &[u8]) -> bool {
    line.windows(word.len()).any(|window| window == word)
}

fn entries(line: &[u8]) -> Vec<Entry> {
    if !mentions(line, b"\"assistant\"") && !mentions(line, b"\"ai-title\"") {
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
        "assistant" if !line.sidechain && !line.failure => {
            line.message.map(spoken).unwrap_or_default()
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
    if let Some(usage) = message.usage {
        found.push(Entry::Usage {
            used_tokens: usage.input_tokens
                + usage.cache_creation_input_tokens
                + usage.cache_read_input_tokens,
        });
    }
    found
}
