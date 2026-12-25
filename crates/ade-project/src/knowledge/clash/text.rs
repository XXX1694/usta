use std::fs;

use super::super::lines::{code_in, lines};
use super::super::source::{Owner, Sort, Source};
use super::super::sources::Knowledge;

pub struct Said<'a> {
    pub number: usize,
    pub text: &'a str,
    pub is_code: bool,
    pub heading: &'a str,
    pub part: usize,
    pub code: Vec<&'a str>,
    low: String,
}

pub struct Page<'a> {
    source: &'a Source,
    whole: String,
}

pub struct Text<'a> {
    pub source: &'a Source,
    pub whole: &'a str,
    pub said: Vec<Said<'a>>,
}

pub fn pages(known: &Knowledge) -> Vec<Page<'_>> {
    known
        .of(Sort::Rules)
        .filter(|source| source.tokens.is_some())
        .filter_map(|source| {
            let whole = fs::read_to_string(source.file.as_ref()?).ok()?;
            Some(Page { source, whole })
        })
        .collect()
}

impl<'a> Page<'a> {
    pub fn new(source: &'a Source, whole: String) -> Self {
        Self { source, whole }
    }
}

impl Page<'_> {
    pub fn text(&self) -> Text<'_> {
        let mut heading = "";
        let mut part = 0;
        let mut said = Vec::new();
        for line in lines(&self.whole) {
            if !line.is_code && line.text.starts_with('#') {
                heading = line.text;
                part += 1;
            }
            said.push(Said {
                number: line.number,
                text: line.text,
                is_code: line.is_code,
                heading,
                part,
                code: code_of(line.text, line.is_code),
                low: line.text.to_lowercase(),
            });
        }
        Text {
            source: self.source,
            whole: &self.whole,
            said,
        }
    }
}

fn code_of(line: &str, is_code: bool) -> Vec<&str> {
    if is_code {
        let line = line.trim();
        return vec![line.strip_prefix("$ ").unwrap_or(line)];
    }
    code_in(line).into_iter().map(|(_, code)| code).collect()
}

impl Text<'_> {
    pub fn is_always_there(&self) -> bool {
        self.source.is_there_from_the_start()
    }

    pub fn is_of_the_project(&self) -> bool {
        matches!(self.source.owner, Owner::Project | Owner::MineHere)
    }
}

impl Said<'_> {
    pub fn is_heading(&self) -> bool {
        !self.is_code && self.text.starts_with('#')
    }

    pub fn has(&self, words: &[&str]) -> bool {
        has_low(&self.low, words)
    }

    pub fn names(&self, words: &[&str]) -> bool {
        words.iter().any(|word| self.low.contains(word))
    }
}

pub fn has(text: &str, words: &[&str]) -> bool {
    has_low(&text.to_lowercase(), words)
}

fn has_low(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| {
        text.match_indices(word).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            before.is_none_or(|letter| !letter.is_alphanumeric())
        })
    })
}
