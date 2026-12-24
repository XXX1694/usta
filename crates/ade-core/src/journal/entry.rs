use std::fmt::{self, Debug, Display, Write as _};
use std::path::Path;

use chrono::{DateTime, Local, Utc};
use tracing::field::{Field, Visit};
use tracing::{Event, Level};
use uuid::Uuid;

use crate::veil;

const WHEN: &str = "%Y-%m-%d %H:%M:%S%.3f";
const MESSAGE: &str = "message";
const BRIDGED: &str = "log.";
const REAL_TARGET: &str = "log.target";

const HIDDEN: &str = "…";
const OWN: &str = "ade";
const SPOKEN: [&str; 8] = [
    "error", "why", "fault", "problem", "also", "reason", "refused", "ended",
];
const OF_USTA: [&str; 9] = [
    "kind", "trouble", "setting", "what", "scene", "platform", "tool", "part", "pause",
];
const LONGEST_WORD: usize = 40;

#[derive(PartialEq, Eq)]
enum Value {
    Number(String),
    Words(String),
}

pub(super) struct Entry {
    at: DateTime<Utc>,
    level: &'static str,
    target: String,
    message: String,
    fields: Vec<(&'static str, Value)>,
}

impl Entry {
    pub(super) fn of(event: &Event<'_>, at: DateTime<Utc>) -> Self {
        let mut entry = Self {
            at,
            level: named(*event.metadata().level()),
            target: event.metadata().target().to_owned(),
            message: String::new(),
            fields: Vec::new(),
        };
        event.record(&mut entry);
        entry
    }

    pub(super) fn is_the_same_as(&self, other: &Self) -> bool {
        self.level == other.level
            && self.target == other.target
            && self.message == other.message
            && self.fields == other.fields
    }

    pub(super) fn line(&self) -> String {
        let (at, level) = (moment(self.at), self.level);
        let message = match self.target.starts_with(OWN) {
            true => self.message.replace(char::is_control, " "),
            false => veil::noted(&self.message),
        };
        let mut line = format!("{at} {level} {}: {message}", self.target);
        for (name, value) in &self.fields {
            let _ = write!(line, " {name}={}", shown(name, value));
        }
        line.push('\n');
        line
    }

    fn keep(&mut self, field: &Field, words: String) {
        match field.name() {
            MESSAGE => self.message = words,
            REAL_TARGET => self.target = words,
            name if name.starts_with(BRIDGED) => {}
            name => self.fields.push((name, Value::Words(words))),
        }
    }

    fn count(&mut self, field: &Field, number: impl Display) {
        let number = Value::Number(number.to_string());
        self.fields.push((field.name(), number));
    }
}

fn shown(name: &str, value: &Value) -> String {
    let words = match value {
        Value::Number(number) if !veil::is_the_name_of_a_secret(name) => return number.clone(),
        Value::Number(_) => return HIDDEN.to_owned(),
        Value::Words(words) => words,
    };
    let is_plain = |it: char| it.is_ascii_alphanumeric() || " _-:.".contains(it);
    let is_of_usta =
        OF_USTA.contains(&name) && words.len() <= LONGEST_WORD && words.chars().all(is_plain);
    let is_an_id = words.len() == uuid::fmt::Hyphenated::LENGTH && Uuid::try_parse(words).is_ok();
    if SPOKEN.contains(&name) {
        veil::noted(words)
    } else if is_of_usta || is_an_id {
        words.clone()
    } else {
        HIDDEN.to_owned()
    }
}

impl Visit for Entry {
    fn record_f64(&mut self, field: &Field, value: f64) {
        self.count(field, value);
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.count(field, value);
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.count(field, value);
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.count(field, value);
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.keep(field, value.to_owned());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.keep(field, format!("{value:?}"));
    }
}

pub(super) fn said(at: DateTime<Utc>, words: &str) -> String {
    format!("{} {words}\n", moment(at))
}

fn moment(at: DateTime<Utc>) -> impl fmt::Display {
    at.with_timezone(&Local).format(WHEN)
}

fn named(level: Level) -> &'static str {
    match level {
        Level::ERROR => "ERROR",
        Level::WARN => "WARN",
        Level::INFO => "INFO",
        Level::DEBUG => "DEBUG",
        Level::TRACE => "TRACE",
    }
}

pub(super) fn place_in_the_code(file: &str) -> String {
    const OF_A_CRATE: &str = "/registry/src/";
    const OF_RUST: &str = "/library/";
    if let Some((_, inside)) = file.split_once(OF_A_CRATE) {
        return inside
            .split_once('/')
            .map_or(inside, |found| found.1)
            .to_owned();
    }
    if let Some((_, inside)) = file.split_once(OF_RUST) {
        return format!("rust/{inside}");
    }
    if Path::new(file).is_relative() {
        return file.to_owned();
    }
    let inside = file.rsplit_once("/crates/").map(|found| found.1);
    let name = || file.rsplit('/').next().unwrap_or_default();
    inside.unwrap_or_else(name).to_owned()
}
