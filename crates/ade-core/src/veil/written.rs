use std::collections::BTreeSet;

use serde_json::Value;

use super::secrets::{holds_a_key, looks_like_a_key, names_a_secret};
use super::{PEM_BEGINS, PEM_ENDS};

const SHORTEST: usize = 8;
const MOST: usize = 2_000;
const SIGNS: [char; 4] = ['"', '\'', '`', ' '];
const PLACES: [&str; 5] = ["/", "~", "./", "../", "file:"];
const HERE: [&str; 3] = ["localhost", "127.0.0.1", "0.0.0.0"];
const FOR_EVERYBODY: [&str; 2] = ["CERTIFICATE", "PUBLIC KEY"];
const DASHES: &str = "-----";
const LINE_IN_QUOTES: &str = "\\n";
const FIELDS_OF_POSTGRES: usize = 5;
const NO_SECRETS: [&str; 6] = [
    "password",
    "postgres",
    "changeme",
    "developer",
    "username",
    "database",
];

#[derive(Default)]
pub(super) struct Written {
    named: BTreeSet<String>,
    of_keys: BTreeSet<String>,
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
        if line.starts_with(['#', ';']) || line.starts_with("//") {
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
                self.named.extend(password.and_then(long_enough));
            }
        }
    }

    fn takes(&mut self, name: &str, value: &str) {
        let value = value.split(" #").next().unwrap_or(value);
        let value = value
            .trim()
            .trim_end_matches([',', ';'])
            .trim_matches(SIGNS);
        if is_told_of(name, value) {
            self.named.extend(long_enough(value));
        }
        let password = password_in_address(value);
        self.named.extend(password.and_then(long_enough));
    }
}

fn pieces(line: &str) -> impl Iterator<Item = &str> {
    let apart = match line.contains(PEM_BEGINS) {
        true => LINE_IN_QUOTES,
        false => "\n",
    };
    line.split(apart).map(|piece| piece.trim_end_matches("\\r"))
}

fn long_enough(value: &str) -> Option<String> {
    let is_long = value.chars().count() >= SHORTEST;
    (is_long && !NO_SECRETS.contains(&value)).then(|| value.to_owned())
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

fn is_told_of(name: &str, value: &str) -> bool {
    let is_a_place = PLACES.iter().any(|place| value.starts_with(place));
    let is_here = HERE.iter().any(|host| value.contains(host)) && !value.contains('@');
    let has = |is: fn(&char) -> bool| value.chars().any(|letter| is(&letter));
    let is_mixed = has(char::is_ascii_digit) && has(char::is_ascii_alphabetic);
    let is_secret = names_a_secret(name) || holds_a_key(value) || looks_like_a_key(value);
    let is_an_address = value.contains("://") && !value.contains('@');
    let is_one_word = !value.contains(char::is_whitespace);
    let is_told = is_secret || (is_mixed && is_one_word && !is_an_address);
    is_told && !is_a_place && !is_here
}
