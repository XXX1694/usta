use std::fs;
use std::path::{Path, PathBuf};

use crate::source::{self, Kind, Token, told};

const NOT_WORDS: &str = include_str!("../../words/not-words.txt");
const CRATES: [&str; 11] = [
    "ade-bench",
    "ade-board",
    "ade-bridge",
    "ade-core",
    "ade-devices",
    "ade-draw",
    "ade-git",
    "ade-mcp",
    "ade-project",
    "ade-terminal",
    "ade-ui",
];
const ENGLISH_ON_PURPOSE: [&str; 2] = ["# english on purpose", "# not moved yet"];
const SAID_TO_NOBODY: [&str; 19] = [
    "trace",
    "debug",
    "info",
    "warn",
    "error",
    "event",
    "bail",
    "anyhow",
    "ensure",
    "context",
    "with_context",
    "expect",
    "panic",
    "unreachable",
    "assert",
    "include_str",
    "include_bytes",
    "env",
    "option_env",
];
const COMPARES: [&str; 10] = [
    "contains",
    "starts_with",
    "ends_with",
    "strip_prefix",
    "strip_suffix",
    "split_once",
    "rsplit_once",
    "find",
    "split",
    "eq",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

struct Lists {
    on_purpose: Vec<&'static str>,
    old: Vec<&'static str>,
    texts: Vec<&'static str>,
}

fn lists() -> Lists {
    let lines = NOT_WORDS.lines().filter(|line| !line.is_empty());
    let mut lists = Lists {
        on_purpose: Vec::new(),
        old: Vec::new(),
        texts: Vec::new(),
    };
    let mut place = 0;
    for line in lines {
        if line.starts_with("# ") {
            place = match line {
                line if line == ENGLISH_ON_PURPOSE[0] => 0,
                line if line == ENGLISH_ON_PURPOSE[1] => 1,
                _ => 2,
            };
            continue;
        }
        match place {
            0 => lists.on_purpose.push(line),
            1 => lists.old.push(line),
            _ => lists.texts.push(line),
        }
    }
    lists
}

fn has_letters(text: &str, least: usize) -> bool {
    text.split(|letter: char| !letter.is_alphabetic())
        .any(|part| part.chars().count() >= least)
}

fn without_holes(text: &str) -> (String, bool) {
    let mut bare = String::new();
    let (mut deep, mut holes) = (0, false);
    for letter in text.replace("{{", "").replace("}}", "").chars() {
        match letter {
            '{' => deep += 1,
            '}' => {
                deep -= 1;
                holes = true;
                bare.push('\0');
            }
            letter if deep == 0 => bare.push(letter),
            _ => {}
        }
    }
    (bare, holes)
}

pub fn is_word(text: &str) -> bool {
    let (bare, has_holes) = without_holes(text);
    let is_plain = |letter: char| letter.is_ascii_lowercase() || "0123456789_./:-".contains(letter);
    let is_a_key = |letter: char| is_plain(letter) || letter == '\0';
    if text.chars().all(is_plain) || bare.chars().all(is_a_key) {
        return false;
    }
    let groups: Vec<&str> = bare.split([' ', '\n']).collect();
    let follow = groups.windows(2).any(|pair| {
        let ends = pair[0].trim_end_matches([',', '.', ':', ';', '?', ')', '”', '’', '"']);
        let is_end = ends.chars().last().is_some_and(char::is_alphabetic);
        let starts = pair[1].trim_start_matches(['(', '“', '‘', '"']);
        is_end && starts.starts_with(char::is_alphabetic)
    });
    let alone = bare.trim_end_matches(['…', '.', ',', ':', '?']);
    let is_name = alone.chars().count() > 1
        && alone.chars().next().is_some_and(char::is_uppercase)
        && alone.chars().skip(1).all(char::is_lowercase);
    (follow && has_letters(&bare, 2)) || is_name || (has_holes && has_letters(&bare, 2))
}

fn callers(tokens: &[Token], at: usize) -> Vec<&str> {
    let mut deep = 0;
    let mut names = Vec::new();
    for before in (0..at).rev() {
        let token = &tokens[before];
        if token.kind != Kind::Sign {
            continue;
        }
        match token.text.as_str() {
            ")" | "]" | "}" => deep += 1,
            "(" | "[" | "{" if deep > 0 => deep -= 1,
            "(" | "[" => {
                let is_macro = before > 0 && tokens[before - 1].is("!");
                let name = before.checked_sub(if is_macro { 2 } else { 1 });
                names.extend(name.map(|name| tokens[name].text.as_str()));
            }
            "{" => break,
            ";" if deep == 0 => break,
            _ => {}
        }
        if names.len() > 3 {
            break;
        }
    }
    names
}

fn is_said(tokens: &[Token], at: usize) -> bool {
    let callers = callers(tokens, at);
    if callers.iter().any(|name| SAID_TO_NOBODY.contains(name)) {
        return false;
    }
    if callers.first().is_some_and(|name| COMPARES.contains(name)) {
        return false;
    }
    if callers.contains(&"error") || told(&tokens[at.saturating_sub(1)..], &["=="]) {
        return false;
    }
    let next = &tokens[(at + 1).min(tokens.len())..];
    let is_a_pattern = told(next, &["|"]) || told(next, &["=", ">"]);
    let is_compared =
        at > 1 && tokens[at - 1].is("=") && (tokens[at - 2].is("=") || tokens[at - 2].is("!"));
    !is_a_pattern && !is_compared
}

fn words_of(path: &Path) -> Vec<(usize, String)> {
    let tokens = source::read(path);
    let texts = tokens.iter().enumerate();
    let texts = texts.filter(|(at, token)| {
        token.kind == Kind::Text && is_word(&token.text) && is_said(&tokens, *at)
    });
    texts
        .map(|(_, token)| (token.line, token.text.clone()))
        .collect()
}

#[test]
fn no_word_outside_the_catalogue() {
    let Lists {
        on_purpose,
        old,
        texts,
    } = lists();
    let mut strange = Vec::new();
    let mut still_old: Vec<&str> = Vec::new();
    for name in CRATES {
        let home = root().join(name).join("src");
        for path in source::files(&home) {
            let place = path.strip_prefix(root()).unwrap().display().to_string();
            if on_purpose.iter().any(|known| place.starts_with(known)) {
                continue;
            }
            let words = words_of(&path);
            let words = words
                .into_iter()
                .filter(|(_, text)| !texts.contains(&text.as_str()));
            let words: Vec<(usize, String)> = words.collect();
            match old.iter().find(|known| place.starts_with(**known)) {
                Some(_) if words.is_empty() => {}
                Some(known) => still_old.push(known),
                None => strange.extend(
                    words
                        .into_iter()
                        .map(|(line, text)| format!("{place}:{line}: {text}")),
                ),
            }
        }
    }
    assert!(
        strange.is_empty(),
        "a word that a person reads belongs into crates/ade-words/words/*.toml:\n{}",
        strange.join("\n")
    );
    let moved: Vec<&&str> = old
        .iter()
        .filter(|known| !still_old.contains(known))
        .collect();
    assert!(
        moved.is_empty(),
        "moved, so take it off the list in words/not-words.txt: {moved:?}"
    );
}

fn as_it_is_called(name: &str) -> String {
    let Some(fact) = name.strip_prefix("facts::") else {
        return name.to_owned();
    };
    let parts = fact.split('_').map(|part| {
        let (first, rest) = part.split_at(1);
        first.to_uppercase() + rest
    });
    format!("Told::{}", parts.collect::<String>())
}

#[test]
fn every_word_is_said() {
    let mut read = String::new();
    for name in CRATES {
        for folder in ["src", "tests"] {
            for path in source::files(&root().join(name).join(folder)) {
                read.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }
    let own = source::files(&root().join("ade-words").join("src"));
    read.extend(own.iter().map(|path| fs::read_to_string(path).unwrap()));
    let silent: Vec<&str> = ade_words::ALL
        .iter()
        .map(|entry| entry.name)
        .filter(|name| {
            let name = as_it_is_called(name);
            let mut found = read.match_indices(&name);
            !found.any(|(at, _)| {
                let next = read[at + name.len()..].chars().next();
                !next.is_some_and(|next| next.is_alphanumeric() || next == '_')
            })
        })
        .collect();
    assert!(silent.is_empty(), "nobody says {silent:?}");
}

#[test]
fn the_guard_knows_a_word_from_a_name() {
    for word in [
        "Open the chat",
        "Commit",
        "Settings…",
        "Get {}",
        "in {name}",
        "Правки",
        "{n} files",
    ] {
        assert!(is_word(word), "{word}");
    }
    for name in [
        "",
        "settings-end",
        "git",
        "#ffffff",
        "{}-{turn}",
        "a/b/c.rs",
        "GET",
        "cmd-shift-h",
        "{} {}",
        "CREATE",
    ] {
        assert!(!is_word(name), "{name}");
    }
}
