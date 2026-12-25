use std::collections::BTreeSet;

use super::{Choices, Kind, Param, Piece, Said, TONGUES, Word};

const FORMS: [&[&str]; 3] = [
    &["one", "other"],
    &["one", "few", "many"],
    &["one", "other"],
];
const NEEDED: usize = 2;
const KEYWORDS: [&str; 39] = [
    "as", "async", "await", "box", "break", "const", "continue", "crate", "do", "dyn", "else",
    "enum", "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match",
    "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
    "true", "type", "unsafe", "use", "where",
];

fn is_name(text: &str) -> bool {
    let is_plain = |letter: char| matches!(letter, 'a'..='z' | '0'..='9' | '_');
    let starts_well = text.starts_with(|first: char| first.is_ascii_lowercase());
    starts_well && text.chars().all(is_plain) && !KEYWORDS.contains(&text) && text != "while"
}

fn named(pieces: &[Piece]) -> BTreeSet<&str> {
    let names = pieces.iter().filter_map(|piece| match piece {
        Piece::Param { name, .. } => Some(name.as_str()),
        Piece::Text(_) => None,
    });
    names.collect()
}

fn says_something(piece: &Piece) -> bool {
    match piece {
        Piece::Text(text) => !text.trim().is_empty(),
        Piece::Param { .. } => true,
    }
}

pub fn mistakes(word: &Word, choices: &Choices) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut of_tongues = Vec::new();
    if !is_name(&word.key) {
        wrong.push("a key is a Rust name in small letters".to_owned());
    }
    let odd = word.with.iter().filter(|param| !is_name(&param.name));
    wrong.extend(odd.map(|param| format!("“{}” cannot name a value", param.name)));
    let names: BTreeSet<&str> = word.with.iter().map(|param| param.name.as_str()).collect();
    if names.len() < word.with.len() {
        wrong.push("one name for two values".to_owned());
    }
    if !is_name(&word.area) {
        wrong.push(format!("“{}” cannot name a file of words", word.area));
    }
    let deciding = word.with.iter().filter(|param| param.kind != Kind::Text);
    if deciding.count() > 1 {
        wrong.push("two numbers in one sentence: split it".to_owned());
    }
    if let Some(Kind::Choice(name)) = word.selector().map(|param| &param.kind)
        && !choices.contains_key(name)
    {
        wrong.push(format!("“{name}” is not in words/choices.toml"));
    }
    for (at, said) in word.said.iter().enumerate() {
        match said {
            Some(said) => {
                let place = word.place_in(at);
                let found = of_a_tongue(word, at, said, choices).into_iter();
                of_tongues.extend(found.map(|said| format!("{place}: {said}")));
            }
            None if at < NEEDED => wrong.push(format!("“{}” is missing", TONGUES[at])),
            None => {}
        }
    }
    let place = word.place();
    wrong
        .into_iter()
        .map(|said| format!("{place}: {said}"))
        .chain(of_tongues)
        .collect()
}

fn of_a_tongue(word: &Word, at: usize, said: &Said, choices: &Choices) -> Vec<String> {
    let tongue = TONGUES[at];
    let selector = word.selector();
    let all: BTreeSet<&str> = word.with.iter().map(|param| param.name.as_str()).collect();
    let quiet: BTreeSet<&str> = selector.iter().map(|param| param.name.as_str()).collect();
    let is_choice = |param: &&Param| matches!(param.kind, Kind::Choice(_));
    let chosen = selector.filter(is_choice).map(|param| param.name.as_str());
    let mut wrong = Vec::new();
    let mut fits = |form: &str, pieces: &[Piece]| {
        let used = named(pieces);
        if !pieces.iter().any(says_something) {
            wrong.push(format!("“{tongue}{form}” is empty"));
        }
        if chosen.is_some_and(|name| used.contains(name)) {
            wrong.push(format!(
                "“{tongue}{form}” cannot show a choice, only follow it"
            ));
        }
        let unknown = used.difference(&all);
        wrong.extend(unknown.map(|name| format!("“{tongue}{form}” asks for {{{name}}}")));
        let silent = all.difference(&used).filter(|name| !quiet.contains(*name));
        wrong.extend(silent.map(|name| format!("“{tongue}{form}” drops {{{name}}}")));
    };
    let forms = match said {
        Said::Plain(pieces) => {
            fits("", pieces);
            let is_choice = matches!(selector.map(|param| &param.kind), Some(Kind::Choice(_)));
            let is_counted = selector.is_some() && at < NEEDED;
            if is_choice || is_counted {
                wrong.push(format!("“{tongue}” needs its forms"));
            }
            return wrong;
        }
        Said::Forms(forms) => forms,
    };
    for (form, pieces) in forms {
        fits(&format!(".{form}"), pieces);
    }
    let wanted: BTreeSet<&str> = match selector.map(|param| &param.kind) {
        Some(Kind::Choice(name)) => {
            let variants = choices.get(name).into_iter().flatten();
            variants.map(String::as_str).collect()
        }
        Some(_) => FORMS[at].iter().copied().collect(),
        None => {
            wrong.push(format!("“{tongue}” has forms and nothing to count"));
            return wrong;
        }
    };
    let given: BTreeSet<&str> = forms.keys().map(String::as_str).collect();
    let missing = wanted.difference(&given);
    wrong.extend(missing.map(|form| format!("“{tongue}.{form}” is missing")));
    let extra = given.difference(&wanted);
    wrong.extend(extra.map(|form| format!("“{tongue}.{form}” is never said")));
    wrong
}
