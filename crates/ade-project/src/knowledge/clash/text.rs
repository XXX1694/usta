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
}

pub struct Text<'a> {
    pub source: &'a Source,
    whole: String,
}

pub fn read(known: &Knowledge) -> Vec<Text<'_>> {
    known
        .of(Sort::Rules)
        .filter(|source| source.tokens.is_some())
        .filter_map(|source| {
            let whole = fs::read_to_string(source.file.as_ref()?).ok()?;
            Some(Text { source, whole })
        })
        .collect()
}

impl Text<'_> {
    pub fn is_always_there(&self) -> bool {
        self.source.is_there_from_the_start()
    }

    pub fn is_of_the_project(&self) -> bool {
        matches!(self.source.owner, Owner::Project | Owner::MineHere)
    }

    pub fn whole(&self) -> &str {
        &self.whole
    }

    pub fn said(&self) -> Vec<Said<'_>> {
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
            });
        }
        said
    }
}

impl<'a> Said<'a> {
    pub fn is_heading(&self) -> bool {
        !self.is_code && self.text.starts_with('#')
    }

    pub fn code(&self) -> Vec<&'a str> {
        if self.is_code {
            let line = self.text.trim();
            return vec![line.strip_prefix("$ ").unwrap_or(line)];
        }
        code_in(self.text)
            .into_iter()
            .map(|(_, code)| code)
            .collect()
    }

    pub fn has(&self, words: &[&str]) -> bool {
        has(self.text, words)
    }
}

pub fn has(text: &str, words: &[&str]) -> bool {
    let text = text.to_lowercase();
    words.iter().any(|word| {
        text.match_indices(word).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            before.is_none_or(|letter| !letter.is_alphanumeric())
        })
    })
}
