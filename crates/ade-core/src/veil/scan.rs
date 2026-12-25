use super::address::{self, SCHEME};
use super::secrets::{
    holds_a_key, is_a_key_with_slashes, is_of_an_environment, is_padded, length_of_a_phrase,
    looks_like_a_key, names_a_secret, names_somebody, opens_a_credential,
};
use super::{EMAIL, KEY, NAME, PATH, PEM_BEGINS};

const QUOTES: [char; 3] = ['"', '\'', '`'];
const APART: [char; 18] = [
    '"', '\'', '`', '(', ')', '[', ']', '{', '}', '<', '>', ',', ';', '|', ':', '=', '&', '?',
];
const AFTER_A_QUOTE: [char; 10] = [',', '.', ';', ':', ')', ']', '}', '!', '?', '>'];
const SAY_A_VALUE: [&str; 3] = ["string", "left", "right"];
const INPUT_AND_OUTPUT: &str = "I/O";
const HIDDEN: &str = "…";
const A_CODE: usize = 8;
const LONGEST: usize = 4 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Care {
    Report,
    Journal,
    Search,
}

struct Scan<'a> {
    rest: &'a str,
    told: String,
    care: Care,
}

pub(super) fn cut(line: &str, longest: usize) -> &str {
    match line
        .char_indices()
        .map(|(at, _)| at)
        .find(|at| *at >= longest)
    {
        Some(end) => &line[..end],
        None => line,
    }
}

pub(super) fn clean(line: &str, care: Care) -> String {
    let short = match care {
        Care::Search => line,
        Care::Report | Care::Journal => cut(line, LONGEST),
    };
    let mut scan = Scan {
        rest: short,
        told: String::with_capacity(line.len()),
        care,
    };
    while scan.goes_on() {}
    if short.len() < line.len() {
        scan.told.push_str(HIDDEN);
    }
    scan.told
}

pub(super) fn closing(inside: &str, quote: char) -> Option<usize> {
    let mut found = inside.rmatch_indices(quote).map(|(at, _)| at);
    found.find(|at| {
        let after = inside[at + quote.len_utf8()..].chars().next();
        let ends = after.is_none_or(|it| it.is_whitespace() || AFTER_A_QUOTE.contains(&it));
        ends && !inside[..*at].ends_with('\\')
    })
}

fn is_a_place(text: &str) -> bool {
    if !text.starts_with(['/', '~']) {
        return false;
    }
    let word = text.split(char::is_whitespace).next().unwrap_or(text);
    word.starts_with("~/") || word.starts_with('/') && word.matches('/').count() > 1
}

impl Scan<'_> {
    fn goes_on(&mut self) -> bool {
        let Some(first) = self.rest.chars().next() else {
            return false;
        };
        let hides_places = self.care != Care::Search;
        if hides_places && is_a_place(self.rest) {
            return self.ends_with(PATH);
        }
        if hides_places && QUOTES.contains(&first) && is_a_place(&self.rest[1..]) {
            return self.hides_what_is_quoted(first, PATH);
        }
        if first.is_whitespace() || APART.contains(&first) {
            return self.keeps(first.len_utf8());
        }
        self.word()
    }

    fn keeps(&mut self, length: usize) -> bool {
        let (kept, rest) = self.rest.split_at(length);
        self.told.push_str(kept);
        self.rest = rest;
        true
    }

    fn puts(&mut self, instead: &str, length: usize) -> bool {
        self.told.push_str(instead);
        self.rest = &self.rest[length..];
        true
    }

    fn ends_with(&mut self, instead: &str) -> bool {
        self.told.push_str(instead);
        self.rest = "";
        false
    }

    fn hides_what_is_quoted(&mut self, quote: char, instead: &str) -> bool {
        self.keeps(quote.len_utf8());
        match closing(self.rest, quote) {
            Some(end) => {
                self.puts(instead, end);
                self.keeps(quote.len_utf8())
            }
            None => self.ends_with(instead),
        }
    }

    fn word(&mut self) -> bool {
        let is_apart = |letter: char| letter.is_whitespace() || APART.contains(&letter);
        let word = self.rest.find(is_apart).unwrap_or(self.rest.len());
        let length = length_of_a_phrase(self.rest).unwrap_or(word);
        let (word, after) = self.rest.split_at(length);
        if after.starts_with(SCHEME) {
            let whole = &self.rest[..address::length_of(self.rest)];
            if self.care == Care::Search {
                return self.puts(&address::told(whole), whole.len());
            }
            return match address::is_of_a_file(whole) {
                true => self.ends_with(PATH),
                false => self.puts(&address::hidden(whole), whole.len()),
            };
        }
        if word.starts_with(PEM_BEGINS) {
            return self.ends_with(KEY);
        }
        if let Some(sign) = self.length_to_a_secret(word, after) {
            self.keeps(length + sign);
            return self.ends_with(KEY);
        }
        if self.care == Care::Search {
            let is_known = instead_of(word) == Some(KEY) || is_a_key_with_slashes(word);
            return match is_known || is_padded(word, after) {
                true => self.puts(KEY, length),
                false if word.contains('/') => {
                    self.puts(&address::without_keys_between(word), length)
                }
                false => self.keeps(length),
            };
        }
        if names_somebody(word) && after.starts_with('=') {
            self.keeps(length + 1);
            let ends = |letter: char| letter.is_whitespace() || letter == ';' || letter == ',';
            let value = self.rest.find(ends).unwrap_or(self.rest.len());
            return self.puts(NAME, value);
        }
        if SAY_A_VALUE.contains(&word) && after.trim_start_matches(':').starts_with(" \"") {
            self.keeps(length + after.find('"').unwrap_or_default());
            return self.hides_what_is_quoted('"', HIDDEN);
        }
        if is_padded(word, after) {
            let padding = after.len() - after.trim_start_matches('=').len();
            return self.puts(KEY, length + padding);
        }
        match instead_of(word) {
            Some(instead) => self.puts(instead, length),
            None => self.keeps(length),
        }
    }

    fn length_to_a_secret(&self, word: &str, after: &str) -> Option<usize> {
        let is_secret = names_a_secret(word);
        let value = after.trim_start();
        let is_there = !value.is_empty();
        if is_of_an_environment(word) && after.len() > 1 && after.starts_with('=') {
            return Some(1);
        }
        if is_secret && let Some(length) = to_the_value(after) {
            return Some(length);
        }
        let next = value.split(char::is_whitespace).next().unwrap_or_default();
        let is_code = |next: &str| next.contains(|it: char| it.is_ascii_digit());
        let stands_alone = match self.care {
            Care::Journal => is_secret || opens_a_credential(word),
            Care::Report | Care::Search => {
                let is_scheme = opens_a_credential(word) && !word.eq_ignore_ascii_case("basic");
                let is_basic = opens_a_credential(word) && next.len() >= A_CODE;
                let is_known = holds_a_key(next) || looks_like_a_key(next);
                is_scheme || is_basic || is_secret && is_code(next) && !is_known
            }
        };
        let is_a_gap = after.starts_with(char::is_whitespace);
        (stands_alone && is_there && is_a_gap).then(|| after.len() - value.len())
    }
}

fn to_the_value(after: &str) -> Option<usize> {
    let bare = after.trim_start_matches(QUOTES).trim_start();
    let value = bare.strip_prefix(['=', ':'])?;
    if value.starts_with(':') || value.trim().is_empty() {
        return None;
    }
    Some(after.len() - value.trim_start().len())
}

fn instead_of(word: &str) -> Option<&'static str> {
    let is_a_person = |at: &str| {
        let found = word.split_once(at);
        found.is_some_and(|(name, place)| !name.is_empty() && !place.is_empty())
    };
    let inner = word.char_indices().skip(1).any(|(_, letter)| letter == '/');
    let is_share = word
        .split('/')
        .all(|part| part.chars().all(|letter| letter.is_ascii_digit()));
    if holds_a_key(word) || looks_like_a_key(word) {
        Some(KEY)
    } else if is_a_person("@") || is_a_person("%40") {
        Some(EMAIL)
    } else if inner && !is_share && word != INPUT_AND_OUTPUT {
        Some(PATH)
    } else {
        None
    }
}
