use std::path::{Path, PathBuf};
use std::{fs, iter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Name,
    Number,
    Text,
    Sign,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    pub line: usize,
}

impl Token {
    pub fn is(&self, text: &str) -> bool {
        self.kind != Kind::Text && self.text == text
    }
}

pub fn files(root: &Path) -> Vec<PathBuf> {
    let mut folders = vec![root.to_owned()];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder).into_iter().flatten().flatten();
        for path in entries.map(|entry| entry.path()) {
            let stem = path.file_stem().unwrap_or_default();
            if stem == "tests" {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

fn word_end(letters: &[char], from: usize) -> usize {
    let is_part = |letter: &char| letter.is_alphanumeric() || *letter == '_';
    from + letters[from..].iter().take_while(|it| is_part(it)).count()
}

fn number_end(letters: &[char], from: usize) -> usize {
    let mut end = word_end(letters, from);
    let is_digit = |at: usize| letters.get(at).is_some_and(char::is_ascii_digit);
    let is_share = letters.get(end) == Some(&'.')
        && letters.get(end + 1) != Some(&'.')
        && !letters
            .get(end + 1)
            .is_some_and(|next| next.is_alphabetic());
    if is_share {
        end += 1;
        if is_digit(end) {
            end = word_end(letters, end);
        }
    }
    end
}

fn quoted_end(letters: &[char], from: usize) -> usize {
    let mut at = from + 1;
    while let Some(letter) = letters.get(at) {
        match letter {
            '\\' => at += 2,
            '"' => return at,
            _ => at += 1,
        }
    }
    at
}

fn raw_text(letters: &[char], from: usize) -> Option<(usize, usize, usize)> {
    let hashes = letters[from + 1..]
        .iter()
        .take_while(|it| **it == '#')
        .count();
    let opens = from + 1 + hashes;
    if letters.get(opens) != Some(&'"') {
        return None;
    }
    let closing: Vec<char> = iter::once('"').chain(iter::repeat_n('#', hashes)).collect();
    let inside = letters[opens + 1..].windows(closing.len());
    let long = inside
        .enumerate()
        .find(|(_, end)| *end == closing.as_slice());
    let ends = opens + 1 + long.map_or(0, |(at, _)| at);
    Some((opens + 1, ends, ends + closing.len()))
}

fn letter_end(letters: &[char], from: usize) -> Option<usize> {
    match (letters.get(from + 1)?, letters.get(from + 2)?) {
        ('\\', _) => {
            let rest = letters[from + 3..].iter().position(|it| *it == '\'')?;
            Some(from + 3 + rest + 1)
        }
        (_, '\'') => Some(from + 3),
        _ => None,
    }
}

pub fn tokens(source: &str) -> Vec<Token> {
    let letters: Vec<char> = source.chars().collect();
    let mut all: Vec<Token> = Vec::new();
    let (mut at, mut line) = (0, 1);
    while let Some(letter) = letters.get(at) {
        let next = letters.get(at + 1);
        let (kind, text, end) = match letter {
            letter if letter.is_whitespace() => {
                line += usize::from(*letter == '\n');
                at += 1;
                continue;
            }
            'r' if matches!(next, Some('"' | '#')) && raw_text(&letters, at).is_some() => {
                let (from, to, end) = raw_text(&letters, at).unwrap_or_default();
                (Kind::Text, letters[from..to].iter().collect(), end)
            }
            '"' => {
                let end = quoted_end(&letters, at).min(letters.len());
                (Kind::Text, letters[at + 1..end].iter().collect(), end + 1)
            }
            '\'' if letter_end(&letters, at).is_some() => {
                let end = letter_end(&letters, at).unwrap_or(at + 1);
                (Kind::Sign, String::from("'"), end)
            }
            letter if letter.is_ascii_digit() => {
                let end = number_end(&letters, at);
                (Kind::Number, letters[at..end].iter().collect(), end)
            }
            letter if letter.is_alphabetic() || *letter == '_' => {
                let end = word_end(&letters, at);
                (Kind::Name, letters[at..end].iter().collect(), end)
            }
            letter => (Kind::Sign, letter.to_string(), at + 1),
        };
        all.push(Token { kind, text, line });
        line += letters[at..end.min(letters.len())]
            .iter()
            .filter(|it| **it == '\n')
            .count();
        at = end;
    }
    all
}

pub fn told(tokens: &[Token], what: &[&str]) -> bool {
    tokens.len() >= what.len() && tokens.iter().zip(what).all(|(token, what)| token.is(what))
}

fn item_end(tokens: &[Token], from: usize) -> usize {
    let mut deep = 0_i32;
    for (at, token) in tokens.iter().enumerate().skip(from) {
        match token.text.as_str() {
            _ if token.kind != Kind::Sign => {}
            "{" | "(" | "[" => deep += 1,
            "}" | ")" | "]" => {
                deep -= 1;
                if deep == 0 && token.is("}") {
                    return at + 1;
                }
            }
            ";" if deep == 0 => return at + 1,
            _ => {}
        }
    }
    tokens.len()
}

pub fn without_tests(tokens: Vec<Token>) -> Vec<Token> {
    const FOR_TESTS: [&str; 7] = ["#", "[", "cfg", "(", "test", ")", "]"];
    let mut kept = Vec::with_capacity(tokens.len());
    let mut at = 0;
    while at < tokens.len() {
        if told(&tokens[at..], &FOR_TESTS) {
            at = item_end(&tokens, at + FOR_TESTS.len());
            continue;
        }
        kept.push(tokens[at].clone());
        at += 1;
    }
    kept
}

pub fn read(path: &Path) -> Vec<Token> {
    without_tests(tokens(&fs::read_to_string(path).unwrap_or_default()))
}
