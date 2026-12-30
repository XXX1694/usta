use std::ops::Range;

use super::langs::{Lang, Spec};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Token {
    Keyword,
    Constant,
    String,
    Number,
    Comment,
    Function,
    Type,
    Property,
    Attribute,
    Tag,
    Operator,
    Punctuation,
    Added,
    Removed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Open {
    #[default]
    Nothing,
    Comment(&'static str),
    Text(&'static str),
}

pub struct Lexer {
    lang: Lang,
    spec: &'static Spec,
    open: Open,
    runs_on: bool,
}

pub type Spans = Vec<(Range<usize>, Token)>;

const OPERATORS: &str = "+-*/%=<>!&|^~?:";
const PUNCTUATION: &str = "()[]{},;.";

struct Line<'a> {
    text: &'a str,
    spans: Spans,
    at: usize,
    last: Option<char>,
    in_tag: bool,
}

impl Line<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn push(&mut self, end: usize, token: Token) {
        if end > self.at {
            self.spans.push((self.at..end, token));
        }
        self.last = self.text[self.at..end].chars().last().or(self.last);
        self.at = end;
    }

    fn next_mark(&self, from: usize) -> Option<char> {
        self.text[from..].chars().find(|c| !c.is_whitespace())
    }
}

impl Lexer {
    pub fn new(lang: Lang) -> Self {
        Self::after(lang, Open::Nothing)
    }

    pub fn after(lang: Lang, open: Open) -> Self {
        Self {
            lang,
            spec: lang.spec(),
            open,
            runs_on: false,
        }
    }

    pub fn open(&self) -> Open {
        self.open
    }

    pub(super) fn runs_on(&self) -> bool {
        self.runs_on
    }

    pub fn line(&mut self, text: &str) -> Spans {
        self.runs_on = false;
        if self.lang == Lang::Diff {
            return diff_line(text);
        }
        let mut line = Line {
            text,
            spans: Vec::new(),
            at: 0,
            last: None,
            in_tag: false,
        };
        if !self.close_open(&mut line) {
            return line.spans;
        }
        if self.spec.sections && text.trim_start().starts_with('[') {
            line.spans.push((0..text.trim_end().len(), Token::Type));
            return line.spans;
        }
        while line.at < text.len() {
            if !self.step(&mut line) {
                break;
            }
        }
        line.spans
    }

    fn close_open(&mut self, line: &mut Line<'_>) -> bool {
        let (close, token) = match self.open {
            Open::Nothing => return true,
            Open::Comment(close) => (close, Token::Comment),
            Open::Text(close) => (close, Token::String),
        };
        match line.text.find(close) {
            Some(found) => {
                line.push(found + close.len(), token);
                self.open = Open::Nothing;
                true
            }
            None => {
                line.push(line.text.len(), token);
                self.runs_on = true;
                false
            }
        }
    }

    fn enclosed(&mut self, line: &mut Line<'_>, open: &str, close: &'static str, token: Token) {
        let start = line.at + open.len();
        match line.text[start..].find(close) {
            Some(found) => line.push(start + found + close.len(), token),
            None => {
                line.push(line.text.len(), token);
                self.runs_on = true;
                self.open = match token {
                    Token::Comment => Open::Comment(close),
                    _ => Open::Text(close),
                };
            }
        }
    }

    fn step(&mut self, line: &mut Line<'_>) -> bool {
        let spec = self.spec;
        let rest = line.rest();
        let Some(first) = rest.chars().next() else {
            return false;
        };
        if first.is_whitespace() {
            line.at += first.len_utf8();
            return true;
        }
        if spec.line_comments.iter().any(|mark| rest.starts_with(mark))
            && (first != '#'
                || line.text[..line.at]
                    .chars()
                    .next_back()
                    .is_none_or(char::is_whitespace))
        {
            line.push(line.text.len(), Token::Comment);
            self.runs_on = true;
            return false;
        }
        if let Some((open, close)) = spec.block_comment
            && rest.starts_with(open)
        {
            self.enclosed(line, open, close, Token::Comment);
            return true;
        }
        if let Some((open, close)) = spec
            .long_strings
            .iter()
            .find(|(open, _)| rest.starts_with(open))
        {
            self.enclosed(line, open, close, Token::String);
            return true;
        }
        if spec.markup {
            return self.markup(line, first);
        }
        if spec.quotes.contains(&first) {
            self.quoted(line, first);
            return true;
        }
        if first.is_ascii_digit() || (self.lang == Lang::Css && first == '#') {
            let end = word_end(line.text, line.at + first.len_utf8(), |c| {
                c.is_alphanumeric() || c == '_' || c == '.'
            });
            line.push(end, Token::Number);
            return true;
        }
        if spec.hash_attributes && (rest.starts_with("#[") || rest.starts_with("#![")) {
            let end = rest
                .find(']')
                .map_or(line.text.len(), |end| line.at + end + 1);
            line.push(end, Token::Attribute);
            return true;
        }
        if spec.at_attributes && first == '@' {
            let end = word_end(line.text, line.at + 1, is_word);
            line.push(end, Token::Attribute);
            return true;
        }
        if first == '$' && spec.commands {
            let end = word_end(line.text, line.at + 1, |c| {
                is_word(c) || c == '{' || c == '}'
            });
            line.push(end, Token::Constant);
            return true;
        }
        if is_word_start(first) {
            self.word(line);
            return true;
        }
        let token = if OPERATORS.contains(first) {
            Token::Operator
        } else if PUNCTUATION.contains(first) {
            Token::Punctuation
        } else {
            line.at += first.len_utf8();
            line.last = Some(first);
            return true;
        };
        line.push(line.at + first.len_utf8(), token);
        true
    }

    fn quoted(&mut self, line: &mut Line<'_>, quote: char) {
        let mut end = line.text.len();
        let mut escaped = false;
        self.runs_on = true;
        for (offset, c) in line.text[line.at + quote.len_utf8()..].char_indices() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == quote {
                end = line.at + quote.len_utf8() + offset + c.len_utf8();
                self.runs_on = false;
                break;
            }
        }
        let key = self.spec.keys && matches!(line.next_mark(end), Some(':' | '='));
        line.push(end, if key { Token::Property } else { Token::String });
    }

    fn word(&mut self, line: &mut Line<'_>) {
        let spec = self.spec;
        let dash = spec.dash_words;
        let end = word_end(line.text, line.at, |c| is_word(c) || (dash && c == '-'));
        let word = &line.text[line.at..end];
        let next = line.next_mark(end);
        let first_word = line.last.is_none_or(|c| "|&;(".contains(c));
        let keyword = if self.lang == Lang::Sql {
            spec.keywords
                .split_whitespace()
                .any(|known| known.eq_ignore_ascii_case(word))
        } else {
            spec.keywords.split_whitespace().any(|known| known == word)
        };
        let token = if keyword {
            Some(Token::Keyword)
        } else if spec.constants.split_whitespace().any(|known| known == word) {
            Some(Token::Constant)
        } else if spec.keys && matches!(next, Some(':' | '=')) {
            Some(Token::Property)
        } else if spec.commands && first_word {
            Some(Token::Function)
        } else if line.last == Some('.') && !spec.keys {
            Some(if next == Some('(') {
                Token::Function
            } else {
                Token::Property
            })
        } else if next == Some('(') || (spec.macros && next == Some('!')) {
            Some(Token::Function)
        } else if word.chars().next().is_some_and(char::is_uppercase) && !spec.keys {
            Some(Token::Type)
        } else {
            None
        };
        match token {
            Some(token) => line.push(end, token),
            None => {
                line.last = word.chars().last();
                line.at = end;
            }
        }
    }

    fn markup(&mut self, line: &mut Line<'_>, first: char) -> bool {
        if first == '<' {
            let after = line.at + 1;
            let name_start = if line.text[after..].starts_with('/') {
                after + 1
            } else {
                after
            };
            line.push(name_start, Token::Punctuation);
            let end = word_end(line.text, line.at, |c| is_word(c) || c == '-' || c == ':');
            line.in_tag = end > line.at;
            line.push(end, Token::Tag);
            return true;
        }
        if line.in_tag {
            if first == '>' || line.rest().starts_with("/>") {
                let end = line.at + if first == '>' { 1 } else { 2 };
                line.push(end, Token::Punctuation);
                line.in_tag = false;
            } else if first == '"' || first == '\'' {
                self.quoted(line, first);
            } else if is_word_start(first) {
                let end = word_end(line.text, line.at, |c| is_word(c) || c == '-' || c == ':');
                line.push(end, Token::Attribute);
            } else {
                line.push(line.at + first.len_utf8(), Token::Operator);
            }
            return true;
        }
        let end = line
            .rest()
            .find('<')
            .map_or(line.text.len(), |end| line.at + end);
        line.last = Some(first);
        line.at = end;
        true
    }
}

fn diff_line(text: &str) -> Spans {
    let token = if text.starts_with("+++") || text.starts_with("---") || text.starts_with("@@") {
        Token::Comment
    } else if text.starts_with('+') {
        Token::Added
    } else if text.starts_with('-') {
        Token::Removed
    } else {
        return Vec::new();
    };
    vec![(0..text.len(), token)]
}

fn is_word_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_end(text: &str, from: usize, keep: impl Fn(char) -> bool) -> usize {
    text[from..]
        .char_indices()
        .find(|(_, c)| !keep(*c))
        .map_or(text.len(), |(offset, _)| from + offset)
}
