use std::borrow::Cow;
use std::cmp::Reverse;
use std::sync::LazyLock;

use crate::{ALL, Entry, Plural, Tongue, plural, tongue};

const HEARD: &str = "heard::";
const ENGLISH: usize = 0;
const RUSSIAN: usize = 1;
const KAZAKH: usize = 2;
const BETWEEN: &str = ". ";
const TOLD_TOO: [&str; 21] = [
    "aim",
    "emulators",
    "given",
    "n",
    "names",
    "other",
    "pages",
    "quoted",
    "role",
    "setting",
    "shown",
    "shut",
    "simulators",
    "time",
    "usual",
    "value",
    "wanted",
    "way",
    "why",
    "words",
    "variant",
];

type Part<'a> = (&'static str, &'a str);

static KNOWN: LazyLock<Vec<(&'static str, &'static Entry)>> = LazyLock::new(|| {
    let mut known = Vec::new();
    for entry in ALL.iter().filter(|entry| entry.name.starts_with(HEARD)) {
        known.extend(entry.said[ENGLISH].iter().map(|form| (*form, entry)));
    }
    known.sort_by_key(|(form, _)| Reverse(own_letters(form)));
    known
});

fn own_letters(form: &str) -> usize {
    let after_holes = form.split('{').enumerate();
    let own = after_holes.map(|(at, piece)| match at {
        0 => piece.len(),
        _ => piece.split_once('}').map_or(0, |(_, own)| own.len()),
    });
    own.sum()
}

fn is_quoted(text: &str) -> bool {
    text.len() > 1 && text.starts_with('"') && text.ends_with('"')
}

fn runs_on(part: &str) -> bool {
    let mut outside_quotes = part.split('"').step_by(2);
    outside_quotes.any(|it| it.contains(BETWEEN))
}

fn may_hold(name: &str, part: &str) -> bool {
    let is_one = || !part.is_empty() && !runs_on(part);
    match name {
        "words" => !part.is_empty(),
        "quoted" => is_quoted(part) && is_one(),
        "role" => part.chars().all(|letter| letter.is_alphabetic()),
        "n" => part.parse::<usize>().is_ok(),
        "number" | "more" | "ahead" | "going" | "all" | "passed" | "step" => {
            part.starts_with(|first: char| first.is_ascii_digit()) && !part.contains(' ')
        }
        "why" => is_one() || KNOWN.iter().any(|(form, _)| *form == part),
        _ => is_one(),
    }
}

fn fits<'a>(form: &'static str, text: &'a str, parts: &mut Vec<Part<'a>>) -> bool {
    let Some((before, after)) = form.split_once('{') else {
        return form == text;
    };
    let Some((name, after)) = after.split_once('}') else {
        return false;
    };
    let Some(text) = text.strip_prefix(before) else {
        return false;
    };
    let next = after.split('{').next().unwrap_or_default();
    let ends: Vec<usize> = match next.is_empty() {
        true => vec![text.len()],
        false => text.match_indices(next).map(|(end, _)| end).collect(),
    };
    ends.into_iter().any(|end| {
        let (part, rest) = text.split_at(end);
        if !may_hold(name, part) {
            return false;
        }
        parts.push((name, part));
        let is_whole = fits(after, rest, parts);
        if !is_whole {
            parts.pop();
        }
        is_whole
    })
}

fn form_of(entry: &Entry, parts: &[Part<'_>], at: usize) -> &'static str {
    let (forms, form_for): (_, fn(usize) -> Plural) = match (entry.said[at], at) {
        ([], _) => (entry.said[ENGLISH], plural::english),
        (forms, RUSSIAN) => (forms, plural::russian),
        (forms, _) => (forms, plural::kazakh),
    };
    let count = parts.iter().find(|(name, _)| *name == "n");
    let count = count.and_then(|(_, count)| count.parse().ok());
    match (forms, count.map(form_for)) {
        ([few, _, _], Some(Plural::Few)) => few,
        ([_, many, _], Some(Plural::Many | Plural::Other)) => many,
        ([_, _, one], Some(Plural::One)) => one,
        ([_, other], Some(Plural::Other)) => other,
        ([only, ..], _) => only,
        ([], _) => "",
    }
}

fn in_own_quotes(text: &str) -> Option<String> {
    let inside = text.strip_prefix('"')?.strip_suffix('"')?;
    let names = inside.split("\", \"").map(|name| format!("«{name}»"));
    Some(names.collect::<Vec<_>>().join(", "))
}

fn filled(form: &str, parts: &[Part<'_>], at: usize) -> String {
    parts.iter().fold(form.to_owned(), |told, (name, part)| {
        let own = || told_again(part, at).or_else(|| in_own_quotes(part));
        let own = TOLD_TOO.contains(name).then(own).flatten();
        let own = own.unwrap_or_else(|| (*part).to_owned());
        told.replacen(&format!("{{{name}}}"), &own, 1)
    })
}

fn whole(english: &str, at: usize) -> Option<String> {
    KNOWN.iter().find_map(|(form, entry)| {
        let mut parts = Vec::new();
        let is_it = fits(form, english, &mut parts);
        is_it.then(|| filled(form_of(entry, &parts, at), &parts, at))
    })
}

fn by_sentences(english: &str, at: usize) -> Option<String> {
    let cuts = english.match_indices(BETWEEN).map(|(dot, _)| dot + 1);
    let cuts: Vec<usize> = cuts.collect();
    let known = cuts.iter().rev().find_map(|cut| {
        let (first, rest) = english.split_at(*cut);
        let rest = rest.trim_start();
        let rest = told_again(rest, at).unwrap_or_else(|| rest.to_owned());
        Some(format!("{} {rest}", whole(first, at)?))
    });
    known.or_else(|| {
        let (first, rest) = english.split_at(*cuts.first()?);
        Some(format!("{first} {}", told_again(rest.trim_start(), at)?))
    })
}

fn told_again(english: &str, at: usize) -> Option<String> {
    whole(english, at).or_else(|| by_sentences(english, at))
}

pub fn again(english: &str) -> Cow<'_, str> {
    let at = match tongue() {
        Tongue::English => return Cow::Borrowed(english),
        Tongue::Russian => RUSSIAN,
        Tongue::Kazakh => KAZAKH,
    };
    told_again(english, at).map_or(Cow::Borrowed(english), Cow::Owned)
}
