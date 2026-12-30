use std::collections::VecDeque;
use std::sync::Arc;

const MOST: usize = 5_000;
const LONGEST: usize = 2_000;
const TIME: usize = 18;
const RUNTIME: &str = "AndroidRuntime";
const TOMBSTONE: &str = "DEBUG";
const BEGINS_A_CRASH: [&str; 6] = [
    "FATAL EXCEPTION",
    "Unhandled Exception:",
    "*** Terminating app due to uncaught exception",
    "Fatal error:",
    "*** *** *** ***",
    "Fatal signal",
];
const OF_A_CRASH: [&str; 7] = ["#", "at ", "Caused by", "Process:", "PID:", "...", "***"];
const WRONG: [&str; 4] = ["error", "exception", "fatal", "failed"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    #[default]
    Verbose,
    Debug,
    Info,
    Warning,
    Error,
    Fatal,
}

impl Level {
    pub const ALL: [Level; 6] = [
        Level::Verbose,
        Level::Debug,
        Level::Info,
        Level::Warning,
        Level::Error,
        Level::Fatal,
    ];

    fn of(letter: &str) -> Option<Self> {
        Some(match letter {
            "V" => Level::Verbose,
            "D" => Level::Debug,
            "I" => Level::Info,
            "W" => Level::Warning,
            "E" => Level::Error,
            "F" | "A" => Level::Fatal,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub number: u64,
    pub at: Arc<str>,
    pub level: Level,
    pub tag: Arc<str>,
    pub text: Arc<str>,
    pub is_a_crash: bool,
}

impl Entry {
    pub fn told(&self) -> String {
        let of = [&*self.at, &*self.tag, &*self.text];
        let parts = of.into_iter().filter(|part| !part.is_empty());
        parts.collect::<Vec<_>>().join(" ")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub least: Level,
    pub sought: String,
}

impl Filter {
    pub fn lets(&self, entry: &Entry) -> bool {
        let sought = self.sought.trim().to_lowercase();
        let is_heavy = entry.level >= self.least || entry.is_a_crash;
        let has = |text: &str| text.to_lowercase().contains(&sought);
        is_heavy && (sought.is_empty() || has(&entry.text) || has(&entry.tag))
    }
}

struct Read<'a> {
    at: &'a str,
    level: Level,
    tag: &'a str,
    text: &'a str,
}

fn is_a_time(at: &str) -> bool {
    let digits = at.bytes().filter(u8::is_ascii_digit).count();
    digits == 13 && at.as_bytes().get(2) == Some(&b'-') && at.as_bytes().get(8) == Some(&b':')
}

fn from_logcat(line: &str) -> Option<Read<'_>> {
    let (at, rest) = line.split_at_checked(TIME)?;
    let (level, rest) = rest.trim_start().split_once('/')?;
    let (head, text) = rest.split_once("):")?;
    let (tag, pid) = head.rsplit_once('(')?;
    let is_whole = is_a_time(at) && pid.trim().bytes().all(|byte| byte.is_ascii_digit());
    is_whole.then_some(Read {
        at,
        level: Level::of(level)?,
        tag: tag.trim(),
        text: text.strip_prefix(' ').unwrap_or(text),
    })
}

fn from_a_console(line: &str) -> Read<'_> {
    let lowered = line.to_lowercase();
    let is_wrong = WRONG.iter().any(|word| lowered.contains(word));
    Read {
        at: "",
        level: if is_wrong { Level::Error } else { Level::Info },
        tag: "",
        text: line,
    }
}

#[derive(Debug, Default)]
pub struct Book {
    entries: VecDeque<Entry>,
    next: u64,
    crashes: bool,
}

impl Book {
    pub fn logcat(&mut self, line: &str) {
        if let Some(read) = from_logcat(line.trim_end()) {
            let is_native = read.tag == TOMBSTONE && read.level == Level::Fatal;
            let is_of_it = read.tag == RUNTIME || is_native;
            self.takes(&read, is_of_it);
        }
    }

    pub(super) fn logcat_after(&mut self, line: &str, known: &mut Vec<Entry>) -> Option<Arc<str>> {
        let read = from_logcat(line.trim_end())?;
        let is_it = |entry: &Entry| *entry.at == *read.at && *entry.text == *read.text;
        if let Some(at) = known.iter().position(is_it) {
            known.remove(at);
            return None;
        }
        let at = read.at.into();
        self.logcat(line);
        Some(at)
    }

    pub fn console(&mut self, line: &str) {
        let line = line.trim_end();
        if !line.trim().is_empty() {
            let text = line.trim_start().trim_start_matches("flutter: ");
            let goes_on = OF_A_CRASH.iter().any(|sign| text.starts_with(sign))
                || text.starts_with(|letter: char| letter.is_ascii_digit());
            self.takes(&from_a_console(line), goes_on);
        }
    }

    fn takes(&mut self, read: &Read<'_>, goes_on: bool) {
        let begins = BEGINS_A_CRASH.iter().any(|sign| read.text.contains(sign));
        self.crashes = begins || (self.crashes && goes_on);
        let mut end = LONGEST.min(read.text.len());
        while !read.text.is_char_boundary(end) {
            end -= 1;
        }
        self.entries.push_back(Entry {
            number: self.next,
            at: read.at.into(),
            level: read.level,
            tag: read.tag.into(),
            text: read.text[..end].into(),
            is_a_crash: self.crashes,
        });
        self.next += 1;
        if self.entries.len() > MOST {
            self.entries.pop_front();
        }
    }

    pub fn adds_a_crash(&mut self, told: &str, app: &str) {
        for block in blocks_about(told, app) {
            let first = block.first().copied().and_then(from_logcat);
            let is_known = first.is_some_and(|first| {
                let is_it = |entry: &Entry| *entry.at == *first.at && *entry.text == *first.text;
                self.entries.iter().any(is_it)
            });
            if !is_known {
                for line in block {
                    self.logcat(line);
                }
            }
        }
        self.crashes = false;
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.entries.iter().cloned().collect()
    }
}

fn blocks_about<'a>(told: &'a str, app: &str) -> Vec<Vec<&'a str>> {
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    for line in told.lines() {
        let Some(read) = from_logcat(line) else {
            continue;
        };
        let begins = BEGINS_A_CRASH.iter().any(|sign| read.text.contains(sign));
        if begins || blocks.is_empty() {
            blocks.push(Vec::new());
        }
        if let Some(block) = blocks.last_mut() {
            block.push(line);
        }
    }
    blocks.retain(|block| block.iter().any(|line| line.contains(app)));
    blocks
}
