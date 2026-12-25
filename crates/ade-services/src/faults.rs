use std::time::{Duration, Instant};

use serde_json::Value;

const LOUD: [&str; 4] = ["ERROR", "FATAL", "CRITICAL", "PANIC"];
const LEVELS: [&str; 10] = [
    "error",
    "err",
    "fatal",
    "critical",
    "crit",
    "panic",
    "alert",
    "emerg",
    "emergency",
    "dpanic",
];
const LEVEL_KEYS: [&str; 5] = ["level", "severity", "lvl", "loglevel", "levelname"];
const STATUS_KEYS: [&str; 3] = ["status", "status_code", "statuscode"];
const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
const PROTOCOL: &str = "HTTP/";
const AROUND: [char; 7] = ['"', '\'', '[', ']', '(', ')', ','];
const SAID_BADLY: [&str; 4] = ["Traceback", "panic:", "Unhandled", "Exception:"];
const NOTHING: [&str; 3] = ["no", "0", "without"];
const EMPTY: [&str; 6] = ["null", "nil", "none", "0", "false", "\"\""];
const NUMBER_OF_AN_ERROR: i64 = 50;
const TRACEBACK: &str = "Traceback";
const GOES_ON: [&str; 5] = ["at ", "File \"", "Caused by", "caused by", "..."];
const LONGEST_TRACE: usize = 80;
const SILENCE: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    #[default]
    Plain,
    Fault,
    Trace,
}

#[derive(Debug, Default)]
pub(crate) struct Trail {
    open: Option<Open>,
}

#[derive(Debug)]
struct Open {
    lines: usize,
    ends_with_its_name: bool,
    at: Instant,
}

impl Trail {
    pub(crate) fn part(&mut self, line: &str, now: Instant) -> Part {
        if let Some(mut open) = self.open.take() {
            let is_near = open.lines < LONGEST_TRACE && now.duration_since(open.at) < SILENCE;
            if is_near && goes_on(line) {
                open.lines += 1;
                open.at = now;
                self.open = Some(open);
                return Part::Trace;
            }
            if is_near && open.ends_with_its_name {
                return Part::Trace;
            }
        }
        if !is_a_fault(line) {
            return Part::Plain;
        }
        self.open = Some(Open {
            lines: 0,
            ends_with_its_name: line.trim_start().starts_with(TRACEBACK),
            at: now,
        });
        Part::Fault
    }
}

fn goes_on(line: &str) -> bool {
    line.starts_with([' ', '\t']) || GOES_ON.iter().any(|sign| line.starts_with(sign))
}

pub fn is_a_fault(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with('{')
        && let Ok(Value::Object(told)) = serde_json::from_str(line)
    {
        return told
            .iter()
            .any(|(key, value)| is_a_loud_level(key, value) || is_a_bad_status(key, value));
    }
    is_said_loudly(line) || has_a_level(line) || is_said_badly(line) || is_a_failed_answer(line)
}

fn is_one_of(known: &[&str], word: &str) -> bool {
    known.iter().any(|known| known.eq_ignore_ascii_case(word))
}

fn is_a_loud_level(key: &str, value: &Value) -> bool {
    if !is_one_of(&LEVEL_KEYS, key) {
        return false;
    }
    match value {
        Value::String(level) => is_one_of(&LEVELS, level),
        Value::Number(level) => level
            .as_i64()
            .is_some_and(|level| level >= NUMBER_OF_AN_ERROR),
        _ => false,
    }
}

fn is_a_bad_status(key: &str, value: &Value) -> bool {
    let status = value.as_i64().filter(|_| is_one_of(&STATUS_KEYS, key));
    status.is_some_and(|status| (500..600).contains(&status))
}

fn is_a_letter(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

fn is_said_loudly(line: &str) -> bool {
    LOUD.iter().any(|loud| {
        line.match_indices(loud).any(|(at, _)| {
            let (before, after) = (&line[..at], &line[at + loud.len()..]);
            let is_a_word = !before.ends_with(is_a_letter) && !after.starts_with(is_a_letter);
            let last = before.split_whitespace().next_back().unwrap_or_default();
            is_a_word && !is_one_of(&NOTHING, last) && !is_empty(after)
        })
    })
}

fn is_empty(after: &str) -> bool {
    let Some(value) = after.strip_prefix(['=', ':']) else {
        return false;
    };
    let value = value.trim_start().to_ascii_lowercase();
    EMPTY.iter().any(|empty| {
        value
            .strip_prefix(empty)
            .is_some_and(|rest| !rest.starts_with(is_a_letter))
    })
}

fn has_a_level(line: &str) -> bool {
    line.split([' ', '\t', ',', '[', ']']).any(|word| {
        word.split_once('=').is_some_and(|(key, value)| {
            is_one_of(&LEVEL_KEYS, key) && is_one_of(&LEVELS, value.trim_matches('"'))
        })
    })
}

fn is_said_badly(line: &str) -> bool {
    SAID_BADLY.iter().any(|sign| line.contains(sign))
}

fn is_a_failed_answer(line: &str) -> bool {
    let mut is_a_request = false;
    for word in line.split([' ', '\t']) {
        let bare = word.trim_matches(AROUND);
        if METHODS.contains(&bare) || bare.starts_with(PROTOCOL) {
            is_a_request = true;
            continue;
        }
        let is_a_status = bare.len() == 3 && bare.bytes().all(|digit| digit.is_ascii_digit());
        if is_a_request && is_a_status {
            return bare.starts_with('5');
        }
    }
    false
}
