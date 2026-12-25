use std::env;
use std::sync::OnceLock;

use super::NAME;
use super::scan::{Care, clean, closing, cut};

const LONGEST: usize = 240;
const READ_AT_MOST: usize = 1_024;
const SHORTEST_PERSON: usize = 3;
const HIDDEN: &str = "…";
const FILE: &str = "<file>";
const GIT: &str = "git";
const LONGEST_COMMAND: usize = 16;
const LONGEST_ENDING: usize = 5;
const QUOTES: [char; 3] = ['"', '\'', '`'];
const BEFORE_A_QUOTE: [char; 9] = ['(', '[', '{', '<', '=', ':', ',', '|', '/'];
const BODIES: [&str; 4] = ["{\"", "[{", "<html", "<!"];
const BEFORE_A_NAME: [&str; 8] = [
    "branch", "branches", "named", "called", "remote", "tag", "project", "->",
];
const TABLES: [&str; 6] = [
    "sessions",
    "projects",
    "trace_events",
    "activity_items",
    "handoff_packets",
    "session_commits",
];

pub fn noted(text: &str) -> String {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let first = lines.next().unwrap_or_default();
    let first = cut(first, READ_AT_MOST).replace(char::is_control, " ");
    let quiet = clean(&without_quotes(without_a_body(&first)), Care::Journal);
    let quiet = without_people(&without_names(&quiet), people());
    let mut told: String = quiet.chars().take(LONGEST).collect();
    if told.len() < quiet.len() {
        told.push_str(HIDDEN);
    }
    match lines.count() {
        0 => told,
        1 => format!("{told} (1 more line)"),
        more => format!("{told} ({more} more lines)"),
    }
}

fn without_a_body(line: &str) -> &str {
    let starts = BODIES.iter().filter_map(|start| line.find(start)).min();
    starts.map_or(line, |at| &line[..at])
}

fn without_quotes(line: &str) -> String {
    let mut told = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(QUOTES) {
        let before = rest[..at].chars().last().or(told.chars().last());
        let opens = before.is_none_or(|it| it.is_whitespace() || BEFORE_A_QUOTE.contains(&it));
        let quote = rest[at..].chars().next().unwrap_or('"');
        let inside = &rest[at + 1..];
        told.push_str(&rest[..=at]);
        rest = inside;
        if !opens {
            continue;
        }
        let end = closing(inside, quote);
        let quoted = &inside[..end.unwrap_or(inside.len())];
        let is_a_sign = !quoted.chars().any(char::is_alphanumeric);
        told.push_str(if is_a_sign { quoted } else { HIDDEN });
        if end.is_some() {
            told.push(quote);
        }
        rest = end.map_or("", |end| &inside[end + 1..]);
    }
    told.push_str(rest);
    told
}

fn without_names(line: &str) -> String {
    let mut told = String::with_capacity(line.len());
    let mut after_git = false;
    for piece in line.split_inclusive(char::is_whitespace) {
        let word = piece.trim_end();
        let bare = word.trim_matches(|it: char| !it.is_alphanumeric() && it != '>');
        if after_git {
            let is_a_command = bare.len() <= LONGEST_COMMAND
                && bare.chars().all(|it| it.is_ascii_lowercase() || it == '-');
            told.push_str(if is_a_command { piece } else { "" });
            told.push_str(HIDDEN);
            return told;
        }
        after_git = bare == GIT;
        if is_a_file(bare) {
            told.push_str(&piece.replace(bare, FILE));
            continue;
        }
        told.push_str(piece);
        if BEFORE_A_NAME.contains(&bare) && piece.len() > word.len() {
            told.push_str(HIDDEN);
            return told;
        }
    }
    told
}

fn is_a_file(word: &str) -> bool {
    let Some((stem, ending)) = word.rsplit_once('.') else {
        return false;
    };
    let is_an_ending = (1..=LONGEST_ENDING).contains(&ending.len())
        && ending.starts_with(|it: char| it.is_ascii_alphabetic())
        && ending.chars().all(|it| it.is_ascii_alphanumeric());
    let names_something = stem.chars().any(char::is_alphanumeric);
    is_an_ending && names_something && !TABLES.contains(&stem) && !word.contains("://")
}

fn people() -> &'static [String] {
    static PEOPLE: OnceLock<Vec<String>> = OnceLock::new();
    PEOPLE.get_or_init(|| {
        let home = env::home_dir();
        let home = home.as_deref().and_then(|home| home.file_name());
        let user = env::var_os("USER");
        let names = [home.map(ToOwned::to_owned), user, computer()];
        names
            .into_iter()
            .flatten()
            .filter_map(|name| name.into_string().ok())
            .map(|name| name.trim_end_matches(".local").to_owned())
            .filter(|name| name.chars().count() >= SHORTEST_PERSON)
            .collect()
    })
}

fn computer() -> Option<std::ffi::OsString> {
    use std::os::unix::ffi::OsStringExt as _;

    let mut name = vec![0_u8; 256];
    let read = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) };
    let end = name.iter().position(|byte| *byte == 0)?;
    name.truncate(end);
    (read == 0).then(|| std::ffi::OsString::from_vec(name))
}

fn without_people(line: &str, people: &[String]) -> String {
    people.iter().fold(line.to_owned(), |line, name| {
        let mut told = String::with_capacity(line.len());
        let mut rest = line.as_str();
        while let Some(at) = rest.find(name.as_str()) {
            let (before, after) = (&rest[..at], &rest[at + name.len()..]);
            let is_a_word = !before.ends_with(char::is_alphanumeric)
                && !after.starts_with(char::is_alphanumeric);
            told.push_str(before);
            told.push_str(if is_a_word { NAME } else { name });
            rest = after;
        }
        told.push_str(rest);
        told
    })
}

const NUMBERS: [char; 3] = ['.', ',', '-'];
const SIGNS: [char; 7] = ['`', '(', ')', ':', ',', ';', '.'];
const SAID_BY_RUST: [&str; 96] = [
    "Option::unwrap",
    "Result::unwrap",
    "Result::expect",
    "Option::expect",
    "Result::unwrap_err",
    "Result::expect_err",
    "None",
    "Err",
    "Ok",
    "RefCell",
    "TLS",
    "Thread",
    "Local",
    "Storage",
    "UTF-8",
    "left",
    "right",
    "==",
    "!=",
    "async",
    "fn",
    "a",
    "add",
    "allocation",
    "already",
    "after",
    "an",
    "and",
    "assertion",
    "at",
    "attempt",
    "before",
    "borrowed",
    "boundary",
    "bounds",
    "but",
    "byte",
    "bytes",
    "called",
    "calculate",
    "cannot",
    "capacity",
    "char",
    "code",
    "completion",
    "destruction",
    "divide",
    "does",
    "during",
    "end",
    "ends",
    "entered",
    "error",
    "explicit",
    "failed",
    "for",
    "greater",
    "implemented",
    "in",
    "index",
    "internal",
    "into",
    "is",
    "len",
    "length",
    "match",
    "memory",
    "multiply",
    "mutably",
    "negate",
    "not",
    "of",
    "on",
    "or",
    "out",
    "overflow",
    "panic",
    "range",
    "remainder",
    "resumed",
    "shift",
    "should",
    "slice",
    "start",
    "starts",
    "string",
    "subtract",
    "than",
    "the",
    "to",
    "unreachable",
    "value",
    "with",
    "yet",
    "zero",
    "by",
];

pub fn panicked(text: &str) -> Option<String> {
    let first = text.lines().next().unwrap_or_default();
    let is_of_rust = |word: &str| {
        let bare = word.trim_matches(SIGNS);
        let is_a_number = |it: char| it.is_ascii_digit() || NUMBERS.contains(&it);
        SAID_BY_RUST.contains(&bare) || bare.is_empty() || bare.chars().all(is_a_number)
    };
    let mut told: Vec<&str> = Vec::new();
    let mut is_whole = true;
    for word in first.split_whitespace() {
        if !is_of_rust(word) {
            is_whole = false;
            break;
        }
        told.push(word);
    }
    let says_much = told.len() > 2 || (is_whole && !told.is_empty());
    says_much.then(|| match is_whole {
        true => told.join(" "),
        false => format!("{} {HIDDEN}", told.join(" ")),
    })
}
