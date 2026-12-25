use crate::frontmatter;

const OPENS: &str = "<!--";
const CLOSES: &str = "-->";
const FENCES: [char; 2] = ['`', '~'];
const SHORTEST_FENCE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    pub number: usize,
    pub text: &'a str,
    pub is_code: bool,
}

pub fn lines(text: &str) -> Vec<Line<'_>> {
    let text = text.trim_start_matches('\u{feff}');
    let body = frontmatter::split(text).map_or(text, |(_, body)| body);
    let before = text[..text.len() - body.len()].matches('\n').count();
    let mut told = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut is_note = false;
    for (at, line) in body.lines().enumerate() {
        let number = before + at + 1;
        let mut text = line;
        let mut is_code = fence.is_some();
        if let Some((letter, length)) = fence {
            if closes(line, letter, length) {
                fence = None;
            }
        } else {
            if !is_note && line.trim_start().starts_with(OPENS) {
                is_note = true;
            }
            if is_note {
                let Some((_, rest)) = line.split_once(CLOSES) else {
                    continue;
                };
                is_note = false;
                text = rest;
                if text.trim().is_empty() {
                    continue;
                }
            }
            fence = opened(text);
            is_code = fence.is_some();
        }
        told.push(Line {
            number,
            text,
            is_code,
        });
    }
    told
}

fn opened(line: &str) -> Option<(char, usize)> {
    let line = line.trim_start();
    FENCES.into_iter().find_map(|letter| {
        let length = run(line, letter);
        (length >= SHORTEST_FENCE).then_some((letter, length))
    })
}

fn closes(line: &str, letter: char, length: usize) -> bool {
    let line = line.trim();
    run(line, letter) >= length && line.chars().all(|next| next == letter)
}

fn run(line: &str, letter: char) -> usize {
    line.chars().take_while(|next| *next == letter).count()
}

pub fn without_code(line: &str) -> String {
    let mut plain = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find('`') {
        let length = run(&rest[at..], '`');
        let inside = &rest[at + length..];
        plain.push_str(&rest[..at]);
        match end_of_code(inside, length) {
            Some(end) => {
                plain.push('`');
                rest = &inside[end + length..];
            }
            None => {
                plain.push_str(&rest[at..at + length]);
                rest = inside;
            }
        }
    }
    plain.push_str(rest);
    plain
}

pub fn code_in(line: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find('`').map(|at| from + at) {
        let length = run(&line[at..], '`');
        let start = at + length;
        match end_of_code(&line[start..], length) {
            Some(end) => {
                found.push((at, line[start..start + end].trim()));
                from = start + end + length;
            }
            None => from = start,
        }
    }
    found
}

fn end_of_code(text: &str, length: usize) -> Option<usize> {
    let mut from = 0;
    while let Some(at) = text[from..].find('`').map(|at| from + at) {
        let found = run(&text[at..], '`');
        if found == length {
            return Some(at);
        }
        from = at + found;
    }
    None
}
