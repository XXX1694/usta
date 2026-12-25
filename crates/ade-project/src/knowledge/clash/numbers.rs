use std::collections::BTreeSet;

use super::text::{Said, Text};
use super::{About, Clash, Measure, Spot};

const LANGUAGES: [&str; 34] = [
    "python",
    "py",
    "typescript",
    "ts",
    "tsx",
    "javascript",
    "js",
    "jsx",
    "rust",
    "rs",
    "dart",
    "yaml",
    "yml",
    "json",
    "css",
    "scss",
    "html",
    "go",
    "java",
    "kotlin",
    "swift",
    "ruby",
    "php",
    "sql",
    "shell",
    "bash",
    "markdown",
    "md",
    "toml",
    "c",
    "vue",
    "proto",
    "makefile",
    "xml",
];
const UNLESS: [&str; 13] = [
    "if ",
    "unless",
    "except",
    "when ",
    "only ",
    "but ",
    "prefer",
    "instead",
    "если",
    "кроме",
    "когда",
    "только",
    "вместо",
];
const MEASURES: [&str; 4] = ["line", "строк", "indent", "отступ"];
const LINE_LENGTHS: std::ops::RangeInclusive<u32> = 60..=200;
const FILE_LENGTHS: std::ops::RangeInclusive<u32> = 100..=5_000;
const INDENTS: std::ops::RangeInclusive<u32> = 1..=8;

struct Measured {
    of: Measure,
    number: u32,
    languages: BTreeSet<String>,
    at: usize,
    spot: Spot,
}

pub fn numbers(texts: &[&Text]) -> Vec<Clash> {
    let mut found: Vec<Clash> = Vec::new();
    let mut known: Vec<Measured> = Vec::new();
    for (at, text) in texts.iter().enumerate() {
        for said in &text.said {
            let Some((of, number)) = measured(said) else {
                continue;
            };
            let one = Measured {
                of,
                number,
                languages: languages(said),
                at,
                spot: Spot::of(text.source, said.number, said.text),
            };
            let other = known.iter().find(|known| {
                known.of == of
                    && known.at != at
                    && known.number != number
                    && known.languages == one.languages
            });
            let is_told = found
                .iter()
                .any(|clash| matches!(clash.about, About::Numbers { of: told, .. } if told == of));
            if let (Some(other), false) = (other, is_told) {
                found.push(Clash {
                    about: About::Numbers {
                        of,
                        first: other.number,
                        second: number,
                    },
                    spots: vec![other.spot.clone(), one.spot.clone()],
                });
            }
            known.push(one);
        }
    }
    found
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn languages(said: &Said) -> BTreeSet<String> {
    let mut named = words(said.text);
    named.extend(words(said.heading));
    named.retain(|word| LANGUAGES.contains(&word.as_str()));
    named.into_iter().collect()
}

fn measured(said: &Said) -> Option<(Measure, u32)> {
    let is_told = !said.is_code && !said.is_heading() && said.names(&MEASURES);
    if !is_told || said.has(&UNLESS) {
        return None;
    }
    let words = words(said.text);
    let mut numbers = words.iter().enumerate().filter_map(|(at, word)| {
        let number: u32 = word.parse().ok()?;
        Some((at, number))
    });
    let (at, number) = numbers.next()?;
    if numbers.next().is_some() {
        return None;
    }
    let has = |begins: &[&str]| {
        words
            .iter()
            .any(|word| begins.iter().any(|begin| word.starts_with(begin)))
    };
    let then = words.get(at + 1).map_or("", String::as_str);
    let is_then = |begins: &[&str]| begins.iter().any(|begin| then.starts_with(begin));
    let is_length = has(&["length", "width", "long", "длин", "ширин"]);
    if is_then(&["space", "пробел"]) && has(&["indent", "отступ"]) {
        return INDENTS
            .contains(&number)
            .then_some((Measure::Indent, number));
    }
    let is_about_parts = has(&["function", "method", "функци", "метод", "commit", "коммит"]);
    if is_about_parts {
        return None;
    }
    let of_a_line = is_then(&["char", "column", "col", "символ", "знак", "колон"]);
    if has(&["line", "строк"]) && (of_a_line || (is_length && then.is_empty())) {
        let fits = LINE_LENGTHS.contains(&number);
        return fits.then_some((Measure::LineLength, number));
    }
    let of_a_file = is_then(&["line", "строк"]) && has(&["file", "файл"]);
    (of_a_file && FILE_LENGTHS.contains(&number)).then_some((Measure::FileLength, number))
}
