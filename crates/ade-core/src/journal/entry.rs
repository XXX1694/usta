use std::fmt::{self, Debug, Write as _};
use std::path::Path;

use chrono::{DateTime, Local, Utc};
use tracing::field::{Field, Visit};
use tracing::{Event, Level};

use crate::veil;

const WHEN: &str = "%Y-%m-%d %H:%M:%S%.3f";
const MESSAGE: &str = "message";
const BRIDGED: &str = "log.";
const REAL_TARGET: &str = "log.target";

pub(super) struct Entry {
    at: DateTime<Utc>,
    level: &'static str,
    target: String,
    message: String,
    fields: Vec<(&'static str, String)>,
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
        let mut line = format!(
            "{at} {level} {}: {}",
            self.target,
            veil::noted(&self.message)
        );
        for (name, value) in &self.fields {
            let _ = write!(line, " {name}={}", veil::noted(value));
        }
        line.push('\n');
        line
    }

    fn keep(&mut self, field: &Field, value: String) {
        match field.name() {
            MESSAGE => self.message = value,
            REAL_TARGET => self.target = value,
            name if name.starts_with(BRIDGED) => {}
            name => self.fields.push((name, value)),
        }
    }
}

impl Visit for Entry {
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
