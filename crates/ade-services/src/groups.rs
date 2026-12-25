use std::sync::Arc;

use ade_core::time;
use ade_core::veil::without_keys;
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::faults::Part;

const MOST_GROUPS: usize = 200;
const LONGEST_EXAMPLE: usize = 81;
const LONGEST_TITLE: usize = 200;
const TRACEBACK: &str = "Traceback";
const SAID_IN: [&str; 4] = ["message", "msg", "error", "err"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const ANY: char = '…';
const HIDDEN: &str = "•••";
const QUOTES: [char; 3] = ['"', '\'', '`'];
const BETWEEN: [char; 7] = ['-', ':', '.', ',', '/', '_', '+'];
const SHORTEST_HEX: usize = 6;
const IN_HEX: &str = "0x";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub title: String,
    pub count: u64,
    pub first: DateTime<Utc>,
    pub last: DateTime<Utc>,
    pub example: Vec<Arc<str>>,
}

#[derive(Debug, Default)]
pub(crate) struct Groups {
    known: Vec<Group>,
    open: Option<Open>,
}

#[derive(Debug)]
enum Open {
    Unnamed(Vec<Arc<str>>),
    Example(String),
}

impl Groups {
    pub(crate) fn hears(&mut self, line: &Arc<str>, part: Part) {
        match part {
            Part::Plain => self.is_told_whole(),
            Part::Fault => {
                self.is_told_whole();
                self.open = Some(match line.trim_start().starts_with(TRACEBACK) {
                    true => Open::Unnamed(vec![Arc::clone(line)]),
                    false => {
                        let title = titled(line);
                        match self.counts(&title, vec![Arc::clone(line)]) {
                            true => Open::Example(title),
                            false => return,
                        }
                    }
                });
            }
            Part::Trace => match &mut self.open {
                Some(Open::Unnamed(lines)) => {
                    lines.push(Arc::clone(line));
                    if !line.starts_with([' ', '\t']) {
                        self.is_told_whole();
                    }
                }
                Some(Open::Example(title)) => {
                    let mut known = self.known.iter_mut();
                    if let Some(group) = known.find(|group| group.title == *title)
                        && group.example.len() < LONGEST_EXAMPLE
                    {
                        group.example.push(Arc::clone(line));
                    }
                }
                None => {}
            },
        }
    }

    pub(crate) fn told(&self) -> Vec<Group> {
        let mut told = self.known.clone();
        told.sort_by_key(|group| std::cmp::Reverse(group.last));
        told
    }

    pub(crate) fn is_told_whole(&mut self) {
        if let Some(Open::Unnamed(lines)) = self.open.take() {
            let title = lines.last().map(|line| titled(line)).unwrap_or_default();
            self.counts(&title, lines);
        }
    }

    fn counts(&mut self, title: &str, example: Vec<Arc<str>>) -> bool {
        let now = time::now();
        if let Some(group) = self.known.iter_mut().find(|group| group.title == title) {
            group.count += 1;
            group.last = now;
            return false;
        }
        if self.known.len() >= MOST_GROUPS {
            let oldest = self.known.iter().enumerate();
            let oldest = oldest.min_by_key(|(_, group)| group.last);
            if let Some((at, _)) = oldest {
                self.known.remove(at);
            }
        }
        self.known.push(Group {
            title: title.to_owned(),
            count: 1,
            first: now,
            last: now,
            example,
        });
        true
    }
}

pub(crate) fn titled(line: &str) -> String {
    let line = line.trim();
    let said = said_in(line);
    let said = without_keys(said.as_deref().unwrap_or(line));
    let said = said.replace(HIDDEN, &ANY.to_string());
    let bare = without_quotes(&said);
    let words: Vec<String> = after_the_time(&bare).map(without_numbers).collect();
    let mut title: String = words.join(" ").chars().take(LONGEST_TITLE).collect();
    if title.is_empty() {
        title.push(ANY);
    }
    title
}

fn said_in(line: &str) -> Option<String> {
    let told = line.starts_with('{').then(|| serde_json::from_str(line));
    let Some(Ok(Value::Object(told))) = told else {
        return None;
    };
    let mut said = SAID_IN.iter().filter_map(|key| told.get(*key)?.as_str());
    said.find(|said| !said.trim().is_empty()).map(str::to_owned)
}

fn without_quotes(line: &str) -> String {
    let mut told = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(QUOTES) {
        let (before, quoted) = rest.split_at(at);
        told.push_str(before);
        let mut letters = quoted.chars();
        let quote = letters.next().unwrap_or(ANY);
        let inside = letters.as_str();
        let begins = !told.ends_with(char::is_alphanumeric);
        match inside.find(quote).filter(|_| begins) {
            Some(ends) => {
                told.push(ANY);
                rest = &inside[ends + quote.len_utf8()..];
            }
            None => {
                told.push(quote);
                rest = inside;
            }
        }
    }
    told.push_str(rest);
    told
}

fn is_a_time(word: &str) -> bool {
    let of_a_time = |letter: char| letter.is_ascii_digit() || "TZ:.,+-/[]".contains(letter);
    word.contains(|letter: char| letter.is_ascii_digit()) && word.chars().all(of_a_time)
}

fn after_the_time(line: &str) -> impl Iterator<Item = &str> {
    let is_a_date = |word: &&str| is_a_time(word) || MONTHS.contains(word);
    line.split_whitespace().skip_while(is_a_date)
}

fn is_a_mark(part: &str) -> bool {
    let part = part.strip_prefix(IN_HEX).unwrap_or(part);
    let is_hex = part.bytes().all(|letter| letter.is_ascii_hexdigit());
    let has_a_digit = part.bytes().any(|letter| letter.is_ascii_digit());
    is_hex && has_a_digit && part.len() >= SHORTEST_HEX
}

fn without_digits(part: &str) -> String {
    let mut told = String::with_capacity(part.len());
    for letter in part.chars() {
        match letter.is_ascii_digit() {
            true if told.ends_with(ANY) => {}
            true => told.push(ANY),
            false => told.push(letter),
        }
    }
    told
}

fn without_marks(name: &str) -> String {
    if is_a_mark(&name.replace('-', "")) {
        return ANY.to_string();
    }
    let parts = name.split('-').map(|part| match is_a_mark(part) {
        true => ANY.to_string(),
        false => without_digits(part),
    });
    parts.collect::<Vec<_>>().join("-")
}

fn without_numbers(word: &str) -> String {
    let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric());
    if bare.contains('@') {
        return word.replacen(bare, &ANY.to_string(), 1);
    }
    let is_of_a_name = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    let mut told = String::with_capacity(word.len());
    let mut rest = word;
    while !rest.is_empty() {
        let ends = rest.find(|letter| !is_of_a_name(letter));
        let (name, after) = rest.split_at(ends.unwrap_or(rest.len()));
        told.push_str(&without_marks(name));
        let next = after.chars().next();
        told.extend(next);
        rest = next.map_or("", |letter| &after[letter.len_utf8()..]);
    }
    joined(&told)
}

fn joined(word: &str) -> String {
    let mut told = String::with_capacity(word.len());
    for letter in word.chars() {
        if letter == ANY {
            let kept = told.trim_end_matches(BETWEEN).len();
            if told[..kept].ends_with(ANY) {
                told.truncate(kept);
                continue;
            }
        }
        told.push(letter);
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_changes_from_time_to_time_is_not_in_the_title() {
        for (line, title) in [
            (
                "2026-12-24T10:00:05Z ERROR payment 5 failed: timeout after 5ms",
                "ERROR payment … failed: timeout after …ms",
            ),
            (
                "Dec 25 14:05:01 web shop[812]: payment refused: trip 4417, payer 90211",
                "web shop[…]: payment refused: trip …, payer …",
            ),
            (
                "[2026-12-24 10:00:05,113] ERROR user anya@example.com at 10.0.0.4:5432",
                "ERROR user … at …",
            ),
            (
                "ERROR relation \"splits_2\" of 'a b' does not exist, isn't it",
                "ERROR relation … of … does not exist, isn't it",
            ),
            (
                "panic: job 6020c294-1a2b-4c3d-8e9f-001122334455 at 0x7ffe12ab",
                "panic: job … at …",
            ),
            (
                r#"{"level":"error","ts":17,"msg":"order 9 lost"}"#,
                "order … lost",
            ),
            ("2026-12-24 10:00:05", "…"),
        ] {
            assert_eq!(titled(line), title, "{line}");
        }
    }
}
