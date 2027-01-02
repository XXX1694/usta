use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::source::{self, Kind, Token};

const KEPT_BY_NAME: [&str; 6] = [
    "opened_by_week",
    "answers_of_the_weeks",
    "asked_what_was_in_the_way",
    "keeps_of_the_week",
    "in_the_clear",
    "WeekAsk",
];
const TABLES: [&str; 3] = ["week_opens", "week_answers", "week_marks"];
const THE_TABLES: &str = "the tables";
const ITEMS: [&str; 8] = [
    "fn", "struct", "enum", "const", "static", "type", "trait", "mod",
];
const SHOWS: [&str; 5] = ["println", "eprintln", "print", "eprint", "dbg"];

const COUNTS_AN_OPENING: [&str; 2] = ["week::Opened", "week::opened"];
const DOORS: [&str; 10] = [
    "ade-ui/src/cockpit/board.rs",
    "ade-ui/src/cockpit/code.rs",
    "ade-ui/src/cockpit/navigation.rs",
    "ade-ui/src/cockpit/phone.rs",
    "ade-ui/src/cockpit/services.rs",
    "ade-ui/src/cockpit/side.rs",
    "ade-ui/src/cockpit/variants.rs",
    "ade-ui/src/command_palette/grown.rs",
    "ade-ui/src/new_task/mod.rs",
    "ade-ui/src/voice/press.rs",
];
const HOLDS_IT: [(&str, &[&str]); 12] = [
    (
        "ade-core/src/store/asks.rs",
        &["WeekAsk", "keeps_of_the_week", "week::WeekAsk"],
    ),
    (
        "ade-core/src/store/week.rs",
        &[
            "WeekAsk",
            "answers_of_the_weeks",
            "asked_what_was_in_the_way",
            "in_the_clear",
            "keeps_of_the_week",
            "opened_by_week",
            THE_TABLES,
            "week::Answer",
            "week::Asked",
            "week::KEPT_ANSWERS",
            "week::KEPT_WEEKS",
            "week::LONGEST_ANSWER",
            "week::Opened",
            "week::Times",
            "week::Week",
            "week::WeekAsk",
        ],
    ),
    (
        "ade-core/src/store/week/forgets.rs",
        &["WeekAsk", "week::WeekAsk"],
    ),
    ("ade-core/src/week.rs", &["WeekAsk", "in_the_clear"]),
    ("ade-ui/src/home/choice.rs", &["week::takes_the_keys"]),
    ("ade-ui/src/home/mod.rs", &["week::card"]),
    (
        "ade-ui/src/settings/here.rs",
        &[
            "WeekAsk",
            "answers_of_the_weeks",
            "opened_by_week",
            "week::Answer",
            "week::AnswerTold",
            "week::KEPT_ANSWERS",
            "week::Times",
            "week::Told",
            "week::Week",
            "week::WeekAsk",
            "week::kept",
            "week::self",
            "week::what_is_counted",
        ],
    ),
    (
        "ade-ui/src/settings/here/table.rs",
        &["week::PartTold", "week::Told", "week::WeekTold"],
    ),
    (
        "ade-ui/src/stage/memory.rs",
        &[
            "WeekAsk",
            "keeps_of_the_week",
            "week::Opened",
            "week::Week",
            "week::WeekAsk",
        ],
    ),
    (
        "ade-ui/src/week/card.rs",
        &[
            "WeekAsk",
            "asked_what_was_in_the_way",
            "week::Asked",
            "week::WeekAsk",
        ],
    ),
    (
        "ade-ui/src/week/mod.rs",
        &["WeekAsk", "week::Opened", "week::Week", "week::WeekAsk"],
    ),
    (
        "ade-ui/src/week/told.rs",
        &[
            "in_the_clear",
            "week::Answer",
            "week::Opened",
            "week::Times",
            "week::Week",
            "week::by_week",
        ],
    ),
];
const LETS_OUT: [(&str, &[&str]); 6] = [
    ("ade-ui/src/settings/here.rs", &["here"]),
    ("ade-ui/src/settings/here/table.rs", &["of"]),
    ("ade-ui/src/stage/memory.rs", &["remembers"]),
    ("ade-ui/src/week/card.rs", &["card", "takes_the_keys"]),
    (
        "ade-ui/src/week/mod.rs",
        &[
            "AnswerTold",
            "PartTold",
            "Told",
            "WeekTold",
            "card",
            "kept",
            "opened",
            "takes_the_keys",
            "told",
            "what_is_counted",
        ],
    ),
    (
        "ade-ui/src/week/told.rs",
        &[
            "AnswerTold",
            "PartTold",
            "Told",
            "WeekTold",
            "name_of",
            "of",
            "times",
            "what_is_counted",
        ],
    ),
];

pub(crate) fn holds_a_week_in_the_window() -> Vec<&'static str> {
    LETS_OUT.iter().map(|(file, _)| *file).collect()
}

fn is_the_path(tokens: &[Token], at: usize) -> bool {
    let next = |by: usize| tokens.get(at + by).is_some_and(|token| token.is(":"));
    let before = |by: usize| at.checked_sub(by).and_then(|at| tokens.get(at));
    let is_a_word = before(3).is_some_and(|token| token.is("say"))
        && before(2).is_some_and(|token| token.is(":"))
        && before(1).is_some_and(|token| token.is(":"));
    tokens[at].is("week") && next(1) && next(2) && !is_a_word
}

fn of_the_path(tokens: &[Token], at: usize) -> Vec<String> {
    let after = &tokens[(at + 3).min(tokens.len())..];
    let named = |token: &Token| format!("week::{}", token.text);
    match after.first() {
        Some(first) if first.is("{") => {
            let inside = after.iter().skip(1).take_while(|token| !token.is("}"));
            let names = inside.filter(|token| token.kind == Kind::Name);
            names.map(named).collect()
        }
        Some(first) if first.kind == Kind::Name => vec![named(first)],
        _ => vec![String::from("week::")],
    }
}

fn named(tokens: &[Token]) -> Vec<String> {
    let mut all = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let is_kept = token.kind == Kind::Name && KEPT_BY_NAME.contains(&token.text.as_str());
        if is_kept {
            all.push(token.text.clone());
        }
        let text = (token.kind == Kind::Text).then_some(&token.text);
        if text.is_some_and(|text| TABLES.iter().any(|table| text.contains(table))) {
            all.push(THE_TABLES.to_owned());
        }
        if is_the_path(tokens, at) {
            all.extend(of_the_path(tokens, at));
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

fn let_out(tokens: &[Token]) -> Vec<String> {
    let mut all = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        if !token.is("pub") {
            continue;
        }
        let mut rest = tokens[at + 1..].iter().peekable();
        if rest.peek().is_some_and(|next| next.is("(")) {
            rest.by_ref().find(|next| next.is(")"));
        }
        let Some(kind) = rest.next() else {
            continue;
        };
        if ITEMS.contains(&kind.text.as_str()) {
            all.extend(rest.next().map(|name| name.text.clone()));
        } else if kind.is("use") {
            let path = rest.take_while(|next| !next.is(";"));
            let names = path.filter(|next| next.kind == Kind::Name);
            all.extend(names.map(|name| name.text.clone()));
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

fn told_to_the_log(tokens: &[Token]) -> Vec<String> {
    let mut told = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let is_shown = token.kind == Kind::Name && SHOWS.contains(&token.text.as_str());
        let follows = |by: usize, sign: &str| tokens.get(at + by).is_some_and(|it| it.is(sign));
        if is_shown && follows(1, "!") {
            told.push(format!("{}: {}!", token.line, token.text));
        }
        if !(token.is("tracing") && follows(1, ":") && follows(2, ":") && follows(4, "!")) {
            continue;
        }
        let mut deep = 0_i32;
        let inside = tokens[at + 5..].iter().take_while(|it| {
            deep += i32::from(it.is("(")) - i32::from(it.is(")"));
            deep > 0
        });
        let names = inside.filter(|it| it.kind == Kind::Name && !it.is("error"));
        told.extend(names.map(|it| format!("{}: {}", it.line, it.text)));
    }
    told
}

pub(crate) fn every_file() -> Vec<(String, Vec<Token>)> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let crates = fs::canonicalize(crates).unwrap();
    let mut homes: Vec<_> = fs::read_dir(&crates).unwrap().flatten().collect();
    homes.sort_by_key(fs::DirEntry::path);
    let mut all = Vec::new();
    for home in homes {
        for file in source::files(&home.path().join("src")) {
            let name = file.strip_prefix(&crates).unwrap();
            all.push((name.to_string_lossy().into_owned(), source::read(&file)));
        }
    }
    all
}

pub(crate) fn written<'a>(pinned: &'a [(&str, &[&str])], file: &str) -> Option<&'a [&'a str]> {
    let found = pinned.iter().find(|(name, _)| *name == file);
    found.map(|(_, names)| *names)
}

#[test]
fn nothing_reads_what_stays_on_this_mac_but_the_chapter_and_the_card() {
    let files = every_file();
    let crates: Vec<&str> = files
        .iter()
        .filter_map(|(file, _)| file.split('/').next())
        .collect();
    for read in ["ade-core", "ade-host", "ade-mcp", "ade-ui", "ade-bridge"] {
        assert!(crates.contains(&read), "{read} was read");
    }
    assert!(files.len() > 1_000, "every file of every crate was read");
    let mut found: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (file, tokens) in &files {
        let names = named(tokens);
        if !names.is_empty() {
            found.insert(file, names);
        }
    }
    for (file, names) in &found {
        let is_a_door = DOORS.contains(file);
        let counts_only = names
            .iter()
            .all(|name| COUNTS_AN_OPENING.contains(&name.as_str()));
        let held = written(&HOLDS_IT, file);
        let is_as_written = held.is_some_and(|held| held == names.as_slice());
        assert!(
            (is_a_door && counts_only) || is_as_written,
            "{file} names {names:?}. What a week holds stays on this Mac and is read by the \
             chapter and the card alone: take the reader away, or, if nothing of it can leave \
             through this file, write the file with these names into this test"
        );
    }
    for file in DOORS.iter().chain(HOLDS_IT.iter().map(|(file, _)| file)) {
        assert!(found.contains_key(file), "{file} names nothing any more");
    }
}

#[test]
fn what_reads_a_week_lets_out_only_what_is_written_here_and_tells_no_log() {
    let files = every_file();
    for (file, _) in HOLDS_IT {
        let tokens = files.iter().find(|(name, _)| name == file);
        let (_, tokens) = tokens.unwrap_or_else(|| panic!("{file} is gone"));
        let told = told_to_the_log(tokens);
        assert!(
            told.is_empty(),
            "{file} tells a log more than an error: {told:?}"
        );
        if file.starts_with("ade-core/") || file.contains("/home/") {
            continue;
        }
        let out = let_out(tokens);
        let pinned = written(&LETS_OUT, file);
        let pinned = pinned.unwrap_or_else(|| panic!("{file} has no list of what it lets out"));
        assert_eq!(
            out, pinned,
            "{file} lets out something new: whoever calls it reads a week through another \
             file. Write the name here only if nothing of a week leaves this Mac through it"
        );
    }
}

#[test]
fn the_guard_of_the_week_sees_a_reader_a_helper_and_a_log() {
    let names = |text: &str| named(&source::tokens(text));
    assert_eq!(names("store.opened_by_week()"), ["opened_by_week"]);
    assert_eq!(
        names("use ade_core::week::{Answer, WeekAsk};"),
        ["WeekAsk", "week::Answer", "week::WeekAsk"]
    );
    assert_eq!(names("crate::week::kept(ask, pen, cx)"), ["week::kept"]);
    assert_eq!(names("\"SELECT words FROM week_answers\""), [THE_TABLES]);
    assert!(names("say::week::stays_here()").is_empty());
    assert!(names("let week = weeks.first();").is_empty());
    let out = |text: &str| let_out(&source::tokens(text));
    assert_eq!(
        out("pub(crate) fn numbers_kept_here(cx: &App) -> String {}"),
        ["numbers_kept_here"]
    );
    assert_eq!(
        out("pub(crate) use told::{Told, of};"),
        ["Told", "of", "told"]
    );
    assert!(out("fn kept() {} struct Read { pub(crate) words: String }").is_empty());
    let told = |text: &str| told_to_the_log(&source::tokens(text));
    assert!(told("tracing::warn!(%error, \"not kept\");").is_empty());
    assert_eq!(
        told("tracing::warn!(%error, words = %answer.words, \"not kept\");"),
        ["1: words", "1: answer", "1: words"]
    );
    assert!(
        told("Err(error) => tracing::warn!(%error, \"not read\"),\n Ok(words) => words,")
            .is_empty()
    );
    assert_eq!(told("dbg!(&answers);"), ["1: dbg!"]);
}
