use std::fs;
use std::path::{Path, PathBuf};

use crate::source::{self, Kind, Token, told};

const NOT_WORDS: &str = include_str!("../../words/not-words.txt");
const ENGLISH_ON_PURPOSE: [&str; 2] = ["# english on purpose", "# not moved yet"];
const SAID_TO_NOBODY: [&str; 18] = [
    "custom",
    "trace!",
    "debug!",
    "info!",
    "warn!",
    "error!",
    "event!",
    "bail!",
    "anyhow!",
    "ensure!",
    "panic!",
    "unreachable!",
    "assert!",
    "include_str!",
    "include_bytes!",
    "env!",
    "option_env!",
    "expect",
];
const HEARD: &str = "heard::";
const OF_ANYHOW: [&str; 2] = ["context", "with_context"];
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

fn crates() -> Vec<String> {
    let folders = fs::read_dir(root()).unwrap().flatten();
    let names = folders.map(|folder| folder.file_name().to_string_lossy().into_owned());
    let mut names: Vec<String> = names.filter(|name| name != "ade-words").collect();
    names.sort();
    names
}

fn covers(known: &str, place: &str) -> bool {
    let inside = place.strip_prefix(known);
    inside.is_some_and(|rest| rest.is_empty() || known.ends_with('/') || rest.starts_with('/'))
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

fn is_a_plain_name(part: &str) -> bool {
    part.chars().count() > 1
        && part.chars().all(char::is_alphabetic)
        && part.chars().skip(1).all(char::is_lowercase)
}

fn is_a_number(part: &str) -> bool {
    !part.is_empty() && part.chars().all(|letter| letter.is_ascii_digit())
}

pub fn is_word(text: &str) -> bool {
    let (bare, has_holes) = without_holes(text);
    let is_plain = |letter: char| letter.is_ascii_lowercase() || "0123456789_./:-".contains(letter);
    let is_a_key = |letter: char| is_plain(letter) || letter == '\0';
    let is_a_constant = |letter: char| letter.is_ascii_uppercase() || "_\0".contains(letter);
    if text.chars().all(is_plain) || bare.chars().all(is_a_key) || bare.chars().all(is_a_constant) {
        return false;
    }
    let groups = bare.split([' ', '\n']);
    let groups: Vec<&str> = groups
        .filter(|it| it.contains(char::is_alphabetic))
        .collect();
    let follow = groups.windows(2).any(|pair| {
        let ends = pair[0].trim_end_matches([',', '.', ':', ';', '?', ')', '”', '’', '"']);
        let is_end = ends.chars().last().is_some_and(char::is_alphabetic);
        let starts = pair[1].trim_start_matches(['(', '“', '‘', '"']);
        is_end && starts.starts_with(char::is_alphabetic)
    });
    let parts = bare.split([' ', '-', '/']);
    let is_named = parts.clone().count() > 1
        && bare.starts_with(char::is_uppercase)
        && parts.clone().next().is_some_and(is_a_plain_name)
        && parts
            .skip(1)
            .all(|part| is_a_plain_name(part) || is_a_number(part));
    let is_short_for = bare.contains(['\'', '’'])
        && bare
            .chars()
            .all(|it| it.is_alphabetic() || "'’".contains(it));
    let alone = bare.trim_end_matches(['…', '.', ',', ':', '?']);
    let is_name = alone.chars().count() > 1
        && alone.chars().next().is_some_and(char::is_uppercase)
        && alone.chars().skip(1).all(char::is_lowercase);
    (follow && has_letters(&bare, 2))
        || is_name
        || is_named
        || is_short_for
        || (has_holes && has_letters(&bare, 2))
}

fn callers(tokens: &[Token], at: usize) -> Vec<String> {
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
                let mark = if is_macro { "!" } else { "" };
                names.extend(name.map(|name| format!("{}{mark}", tokens[name].text)));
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

fn is_said(tokens: &[Token], at: usize, uses_anyhow: bool) -> bool {
    let callers = callers(tokens, at);
    let is_one_of = |known: &[&str]| callers.iter().any(|name| known.contains(&name.as_str()));
    if is_one_of(&SAID_TO_NOBODY) || (uses_anyhow && is_one_of(&OF_ANYHOW)) {
        return false;
    }
    let first = callers.first().map(String::as_str).unwrap_or_default();
    let is_an_error = at > 2 && told(&tokens[at - 3..], &["[", "error", "("]);
    if COMPARES.contains(&first) || is_an_error {
        return false;
    }
    let next = &tokens[(at + 1).min(tokens.len())..];
    let is_a_pattern = told(next, &["|"]) || told(next, &["=", ">"]);
    let is_compared =
        at > 1 && tokens[at - 1].is("=") && (tokens[at - 2].is("=") || tokens[at - 2].is("!"));
    !is_a_pattern && !is_compared
}

fn is_glued(tokens: &[Token], at: usize) -> bool {
    let text = &tokens[at].text;
    match callers(tokens, at).first().map(String::as_str) {
        Some("counted") => has_letters(text, 2),
        Some("join") => text.contains(' ') && has_letters(text, 2),
        _ => false,
    }
}

fn words_in(tokens: &[Token]) -> Vec<(usize, String)> {
    let uses_anyhow = tokens.iter().any(|token| token.is("anyhow"));
    let texts = tokens.iter().enumerate();
    let texts = texts.filter(|(at, token)| {
        let is_text = token.kind == Kind::Text;
        let is_read = is_text && is_word(&token.text) && is_said(tokens, *at, uses_anyhow);
        is_read || (is_text && is_glued(tokens, *at))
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
    for name in crates() {
        let home = root().join(&name).join("src");
        for path in source::files(&home) {
            let place = path.strip_prefix(root()).unwrap().display().to_string();
            if on_purpose.iter().any(|known| covers(known, &place)) {
                continue;
            }
            let words = words_in(&source::read(&path));
            let words = words
                .into_iter()
                .filter(|(_, text)| !texts.contains(&text.as_str()));
            let words: Vec<(usize, String)> = words.collect();
            match old.iter().find(|known| covers(known, &place)) {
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
    for name in crates() {
        for folder in ["src", "tests"] {
            for path in source::files(&root().join(&name).join(folder)) {
                read.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }
    let own = source::files(&root().join("ade-words").join("src"));
    read.extend(own.iter().map(|path| fs::read_to_string(path).unwrap()));
    let silent: Vec<&str> = ade_words::ALL
        .iter()
        .map(|entry| entry.name)
        .filter(|name| !name.starts_with(HEARD))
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
        "Don't",
        "Read-only",
        "On/Off",
        "Top 5",
        "Over 4,000 characters",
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

#[test]
fn the_guard_reads_a_toast_and_leaves_the_journal() {
    let found = |text: &str| words_in(&source::tokens(text)).len();
    for said in [
        "Toast::info(\"The folder is gone\")",
        "Toast::error(\"The folder is gone\")",
        "menu.context(\"Open the folder\")",
        "counted(n, \"file\")",
        "names.join(\" and \")",
        "Button::new(id).label(\"Open\")",
    ] {
        assert_eq!(found(said), 1, "{said}");
    }
    for quiet in [
        "tracing::info!(\"the folder is gone\")",
        "warn!(%error, \"The folder is gone\")",
        "use anyhow::Context; read(path).context(\"reading the folder\")",
        "text.starts_with(\"The folder\")",
        "match said { \"The folder is gone\" => 1 }",
        "said == \"The folder is gone\"",
        "#[error(\"the folder {path} is gone\")]",
        "parts.join(\", \")",
        "folder.join(\"pool.lock\")",
    ] {
        assert_eq!(found(quiet), 0, "{quiet}");
    }
    assert!(covers("ade-ui/src/stage", "ade-ui/src/stage/mod.rs"));
    assert!(!covers("ade-ui/src/stage", "ade-ui/src/stages/mod.rs"));
}
