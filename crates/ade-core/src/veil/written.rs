use std::collections::BTreeSet;

use serde_json::Value;

use super::printed::{is_a_place, named_in};
use super::secrets::{
    hides_a_key, holds_a_key, is_a_key_with_slashes, is_of_an_environment,
    names_a_secret_of_a_place,
};
use super::{PEM_BEGINS, PEM_ENDS};

pub(super) const SHORTEST: usize = 8;
const MOST: usize = 10_000;
const QUOTES: [char; 3] = ['"', '\'', '`'];
const SIGNS: [char; 4] = ['"', '\'', '`', ' '];
const HERE: [&str; 3] = ["localhost", "127.0.0.1", "0.0.0.0"];
const FOR_EVERYBODY: [&str; 2] = ["CERTIFICATE", "PUBLIC KEY"];
const DASHES: &str = "-----";
const LINE_IN_QUOTES: &str = "\\n";
const FIELDS_OF_POSTGRES: usize = 5;
const COMMENTS: [&str; 3] = ["#", ";", "//"];
const SPLIT_A_TABLE: [char; 2] = [',', ';'];
const NO_SECRETS: [&str; 16] = [
    "password",
    "postgres",
    "changeme",
    "developer",
    "username",
    "database",
    "string",
    "required",
    "optional",
    "undefined",
    "nullable",
    "disabled",
    "enabled",
    "redacted",
    "production",
    "development",
];

#[derive(Default)]
pub(super) struct Written {
    named: BTreeSet<String>,
    of_keys: BTreeSet<String>,
    misses: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Within {
    Nothing,
    Key,
    ForEverybody,
}

impl Written {
    pub(super) fn reads(&mut self, text: &str) {
        match serde_json::from_str::<Value>(text) {
            Ok(whole @ (Value::Object(_) | Value::Array(_))) => self.reads_fields("", &whole),
            _ => self.reads_lines(text),
        }
    }

    pub(super) fn has_missed(&self) -> bool {
        self.misses || self.named.len() + self.of_keys.len() > MOST
    }

    pub(super) fn all(self) -> BTreeSet<String> {
        self.named
            .into_iter()
            .chain(self.of_keys)
            .take(MOST)
            .collect()
    }

    fn reads_fields(&mut self, name: &str, value: &Value) {
        match value {
            Value::String(text) if text.contains(PEM_BEGINS) => self.reads_lines(text),
            Value::String(text) => self.takes(name, text),
            Value::Number(number) => self.takes(name, &number.to_string()),
            Value::Array(all) => all.iter().for_each(|one| self.reads_fields(name, one)),
            Value::Object(all) => all
                .iter()
                .for_each(|(name, one)| self.reads_fields(name, one)),
            Value::Null | Value::Bool(_) => {}
        }
    }

    fn reads_lines(&mut self, text: &str) {
        if self.reads_a_lone_word(text) {
            return;
        }
        let mut within = Within::Nothing;
        for line in text.lines().flat_map(pieces).map(str::trim) {
            if let Some((_, header)) = line.split_once(PEM_BEGINS) {
                let (kind, body) = header.split_once(DASHES).unwrap_or((header, ""));
                within = match FOR_EVERYBODY.iter().any(|known| kind.contains(known)) {
                    true => Within::ForEverybody,
                    false => Within::Key,
                };
                let body = body.split(PEM_ENDS).next().unwrap_or_default();
                for word in body.split_whitespace() {
                    self.takes_of_a_key(within, word);
                }
            } else if within != Within::Nothing && is_of_a_key(line) {
                self.takes_of_a_key(within, line);
            } else {
                self.reads_line(line);
            }
            if line.contains(PEM_ENDS) {
                within = Within::Nothing;
            }
        }
    }

    fn reads_a_lone_word(&mut self, text: &str) -> bool {
        let mut lines = text.lines().map(str::trim).filter(|line| is_telling(line));
        let (Some(line), None) = (lines.next(), lines.next()) else {
            return false;
        };
        let name = line.split_once(['=', ':']).map(|(name, _)| name);
        let is_of_one_word = !line.contains(char::is_whitespace) && !line.contains(DASHES);
        let is_a_value = name.is_none() || holds_a_key(line) || hides_a_key(line);
        if !is_of_one_word || !is_a_value || name.is_some_and(is_of_an_environment) {
            return false;
        }
        match long_enough(line.trim_matches(SIGNS)) {
            Some(word) => self.named.extend([word]),
            None => self.misses = true,
        }
        true
    }

    fn reads_a_table(&mut self, line: &str) {
        let cells = line.split(|it: char| it.is_whitespace() || SPLIT_A_TABLE.contains(&it));
        let cells = cells.map(|cell| cell.trim_matches(SIGNS));
        let is_a_key =
            |cell: &&str| holds_a_key(cell) || hides_a_key(cell) || is_a_key_with_slashes(cell);
        self.named
            .extend(cells.filter(is_a_key).filter_map(long_enough));
        self.misses = true;
    }

    fn takes_of_a_key(&mut self, within: Within, line: &str) {
        if within == Within::Key && is_of_a_key(line) {
            self.of_keys.extend(long_enough(line.trim_matches(SIGNS)));
        }
    }

    fn reads_line(&mut self, line: &str) {
        if let Some(password) = password_of_postgres(line) {
            self.named.extend(long_enough(password));
            return;
        }
        let line = without_the_registry(line);
        if !is_telling(line) {
            return;
        }
        match line.split_once(['=', ':']) {
            Some((name, value)) => {
                let name = name.trim().trim_start_matches("export ");
                self.takes(name.trim_matches(SIGNS), value);
            }
            None => {
                let mut words = line.split_whitespace();
                let password = words.find(|word| *word == "password").and(words.next());
                match password {
                    Some(password) => self.named.extend(long_enough(password)),
                    None => self.reads_a_table(line),
                }
            }
        }
    }

    fn takes(&mut self, name: &str, value: &str) {
        let value = own_words(value);
        if is_told_of(name, value) {
            self.named.extend(long_enough(value));
            self.named.extend(long_enough(&without_escapes(value)));
        }
        if let Some(password) = password_in_address(value) {
            self.named.extend(long_enough(password));
            self.named.extend(long_enough(&without_percents(password)));
        }
        self.named.extend(named_in(value).filter_map(long_enough));
    }
}

fn own_words(value: &str) -> &str {
    let value = value.trim();
    let quote = value.chars().next().filter(|first| QUOTES.contains(first));
    let quoted = quote.and_then(|quote| {
        let inside = &value[1..];
        inside.rfind(quote).map(|ends| &inside[..ends])
    });
    quoted.unwrap_or_else(|| {
        let bare = value.split(" #").next().unwrap_or(value);
        let bare = bare.trim().trim_end_matches([',', ';']);
        bare.trim_matches(SIGNS)
    })
}

fn without_escapes(value: &str) -> String {
    let mut told = String::with_capacity(value.len());
    let mut letters = value.chars().peekable();
    while let Some(letter) = letters.next() {
        let is_an_escape = letters.peek().is_some_and(char::is_ascii_punctuation);
        match letter {
            '\\' if is_an_escape => told.extend(letters.next()),
            _ => told.push(letter),
        }
    }
    told
}

fn without_percents(value: &str) -> String {
    let mut told = Vec::with_capacity(value.len());
    let mut rest = value.as_bytes();
    while let [first, after @ ..] = rest {
        let code = (*first == b'%').then(|| after.get(..2)).flatten();
        let code = code.and_then(|code| std::str::from_utf8(code).ok());
        match code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => {
                told.push(byte);
                rest = &after[2..];
            }
            None => {
                told.push(*first);
                rest = after;
            }
        }
    }
    String::from_utf8_lossy(&told).into_owned()
}

fn pieces(line: &str) -> impl Iterator<Item = &str> {
    let apart = match line.contains(PEM_BEGINS) {
        true => LINE_IN_QUOTES,
        false => "\n",
    };
    line.split(apart).map(|piece| piece.trim_end_matches("\\r"))
}

fn is_telling(line: &str) -> bool {
    let is_a_comment = COMMENTS.iter().any(|sign| line.starts_with(sign));
    let of_npm = line.starts_with("//") && line.contains("/:");
    let is_a_heading = line.starts_with('[') && line.ends_with(']');
    (!is_a_comment || of_npm) && !is_a_heading && line.contains(char::is_alphanumeric)
}

pub(super) fn is_harmless(value: &str) -> bool {
    let value = value.to_lowercase();
    NO_SECRETS.contains(&&*value) || matches!(&*value, "true" | "false" | "null" | "none")
}

fn long_enough(value: &str) -> Option<String> {
    let is_long = value.chars().count() >= SHORTEST;
    (is_long && !is_harmless(value)).then(|| value.to_owned())
}

fn is_of_a_key(line: &str) -> bool {
    let word = line.trim_matches(SIGNS).trim_end_matches('=');
    let is_known = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '+' | '/');
    !word.is_empty() && word.chars().all(is_known)
}

fn password_of_postgres(line: &str) -> Option<&str> {
    let fields: Vec<&str> = line.splitn(FIELDS_OF_POSTGRES, ':').collect();
    let [_, port, _, _, password] = fields[..] else {
        return None;
    };
    let is_a_port = port == "*" || !port.is_empty() && port.chars().all(|it| it.is_ascii_digit());
    is_a_port.then_some(password)
}

fn without_the_registry(line: &str) -> &str {
    let of_npm = line.strip_prefix("//").and_then(|it| it.split_once("/:"));
    of_npm.map_or(line, |(_, rest)| rest)
}

fn password_in_address(value: &str) -> Option<&str> {
    let (_, rest) = value.split_once("://")?;
    let (person, _) = rest.rsplit_once('@')?;
    person.split_once(':').map(|(_, password)| password)
}

fn is_an_id(value: &str) -> bool {
    let lengths = value.split('-').map(str::len);
    let is_of_one = lengths.eq([8, 4, 4, 4, 12]);
    is_of_one && value.chars().all(|it| it.is_ascii_hexdigit() || it == '-')
}

fn is_told_of(name: &str, value: &str) -> bool {
    let is_a_place = is_a_place(value) || value.starts_with("file:");
    let is_here = HERE.iter().any(|host| value.contains(host)) && !value.contains('@');
    let is_an_address = value.contains("://");
    let is_random = hides_a_key(value) && !is_an_address && !is_an_id(value);
    let is_secret = names_a_secret_of_a_place(name) || holds_a_key(value) || is_random;
    is_secret && !is_a_place && !is_here
}
