use std::mem;

const DEEPEST: usize = 48;
pub(crate) const SUBSTITUTED: &str = "$()";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub words: Vec<String>,
    pub writes: Vec<String>,
    pub given: Vec<String>,
    awaits: Vec<usize>,
}

impl Step {
    pub(crate) fn of(words: &[String]) -> Self {
        Self {
            words: words.to_vec(),
            ..Self::default()
        }
    }
}

pub fn steps(command: &str) -> Option<Vec<Step>> {
    let mut scanner = Scanner {
        text: command.chars().collect(),
        at: 0,
        depth: 0,
        heredocs: Vec::new(),
        met: 0,
        steps: Vec::new(),
    };
    scanner.list(None)?;
    Some(scanner.steps)
}

#[derive(Default)]
enum Role {
    #[default]
    Word,
    Skipped,
    Written,
    Given,
}

struct Heredoc {
    number: usize,
    mark: String,
    indented: bool,
}

#[derive(Default)]
struct Line {
    step: Step,
    word: Option<String>,
    role: Role,
    testing: bool,
}

impl Line {
    fn word(&mut self) -> &mut String {
        self.word.get_or_insert_default()
    }

    fn close_word(&mut self) {
        let Some(word) = self.word.take() else {
            return;
        };
        match mem::take(&mut self.role) {
            Role::Word => {
                match word.as_str() {
                    "[[" => self.testing = true,
                    "]]" => self.testing = false,
                    _ => {}
                }
                self.step.words.push(word);
            }
            Role::Skipped => {}
            Role::Written => self.step.writes.push(word),
            Role::Given => self.step.given.push(word),
        }
    }

    fn close_before_redirect(&mut self) {
        let descriptor = self.word.as_ref().is_some_and(|word| {
            !word.is_empty() && word.chars().all(|letter| letter.is_ascii_digit())
        });
        if descriptor {
            self.word = None;
        } else {
            self.close_word();
        }
    }

    fn ends_in_arrow(&self) -> bool {
        self.word
            .as_ref()
            .is_some_and(|word| word.ends_with(['-', '=']))
    }
}

struct Scanner {
    text: Vec<char>,
    at: usize,
    depth: usize,
    heredocs: Vec<Heredoc>,
    met: usize,
    steps: Vec<Step>,
}

impl Scanner {
    fn peek(&self) -> Option<char> {
        self.text.get(self.at).copied()
    }

    fn take(&mut self) -> Option<char> {
        let next = self.peek()?;
        self.at += 1;
        Some(next)
    }

    fn eat(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(wanted);
        self.at += usize::from(found);
        found
    }

    fn finish(&mut self, line: &mut Line) {
        line.close_word();
        line.role = Role::Word;
        let step = mem::take(&mut line.step);
        if step != Step::default() {
            self.steps.push(step);
        }
    }

    fn nested(&mut self, end: char) -> Option<()> {
        if self.depth == DEEPEST {
            return None;
        }
        self.depth += 1;
        self.list(Some(end))?;
        self.depth -= 1;
        Some(())
    }

    fn list(&mut self, end: Option<char>) -> Option<()> {
        let mut line = Line::default();
        while let Some(next) = self.take() {
            if Some(next) == end {
                self.finish(&mut line);
                return Some(());
            }
            match next {
                ' ' | '\t' | '\r' => line.close_word(),
                '\n' => {
                    self.finish(&mut line);
                    self.skip_heredocs();
                }
                ';' | '|' | ')' => self.finish(&mut line),
                '&' if self.eat('>') => {
                    line.close_word();
                    self.eat('>');
                    line.role = Role::Written;
                }
                '&' => self.finish(&mut line),
                '(' if line.word.is_none() && self.eat('(') => self.skip_arithmetic()?,
                '(' => {
                    self.finish(&mut line);
                    self.nested(')')?;
                }
                '#' if line.word.is_none() => self.skip_comment(),
                '\'' => {
                    let quoted = self.quoted()?;
                    line.word().push_str(&quoted);
                }
                '"' => self.double_quoted(line.word())?,
                '\\' => match self.take() {
                    Some('\n') | None => {}
                    Some(letter) => line.word().push(letter),
                },
                '`' => {
                    self.nested('`')?;
                    line.word().push_str(SUBSTITUTED);
                }
                '$' if self.eat('\'') => {
                    let quoted = self.escaped_quoted()?;
                    line.word().push_str(&quoted);
                }
                '$' if self.peek() == Some('"') => {}
                '$' => self.expansion(line.word())?,
                '<' => self.input(&mut line)?,
                '>' => self.output(&mut line)?,
                letter => line.word().push(letter),
            }
        }
        self.finish(&mut line);
        end.is_none().then_some(())
    }

    fn quoted(&mut self) -> Option<String> {
        let mut text = String::new();
        loop {
            match self.take()? {
                '\'' => return Some(text),
                letter => text.push(letter),
            }
        }
    }

    fn escaped_quoted(&mut self) -> Option<String> {
        let mut text = String::new();
        loop {
            match self.take()? {
                '\'' => return Some(text),
                '\\' => text.push(self.take()?),
                letter => text.push(letter),
            }
        }
    }

    fn double_quoted(&mut self, word: &mut String) -> Option<()> {
        loop {
            match self.take()? {
                '"' => return Some(()),
                '\\' => match self.take()? {
                    '\n' => {}
                    letter @ ('$' | '`' | '"' | '\\') => word.push(letter),
                    letter => word.extend(['\\', letter]),
                },
                '`' => {
                    self.nested('`')?;
                    word.push_str(SUBSTITUTED);
                }
                '$' => self.expansion(word)?,
                letter => word.push(letter),
            }
        }
    }

    fn expansion(&mut self, word: &mut String) -> Option<()> {
        if self.eat('(') {
            if self.eat('(') {
                self.skip_arithmetic()?;
            } else {
                self.nested(')')?;
            }
            word.push_str(SUBSTITUTED);
            return Some(());
        }
        word.push('$');
        if self.eat('{') {
            word.push('{');
            let mut open = 1;
            while open > 0 {
                let letter = self.take()?;
                match letter {
                    '{' => open += 1,
                    '}' => open -= 1,
                    _ => {}
                }
                word.push(letter);
            }
        }
        Some(())
    }

    fn input(&mut self, line: &mut Line) -> Option<()> {
        if line.testing {
            line.close_word();
            return Some(());
        }
        if self.eat('(') {
            self.nested(')')?;
            line.word().push_str(SUBSTITUTED);
            return Some(());
        }
        line.close_before_redirect();
        if self.eat('<') {
            if self.eat('<') {
                line.role = Role::Given;
                return Some(());
            }
            let indented = self.eat('-');
            let mark = self.mark()?;
            let number = self.met;
            self.met += 1;
            line.step.awaits.push(number);
            self.heredocs.push(Heredoc {
                number,
                mark,
                indented,
            });
            return Some(());
        }
        if !self.eat('&') {
            self.eat('>');
        }
        line.role = Role::Skipped;
        Some(())
    }

    fn output(&mut self, line: &mut Line) -> Option<()> {
        if line.testing {
            line.close_word();
            return Some(());
        }
        if line.ends_in_arrow() {
            line.word().push('>');
            return Some(());
        }
        if self.eat('(') {
            self.nested(')')?;
            line.word().push_str(SUBSTITUTED);
            return Some(());
        }
        line.close_before_redirect();
        let duplicates = !self.eat('>')
            && !self.eat('|')
            && self.eat('&')
            && self
                .peek()
                .is_some_and(|next| next == '-' || next.is_ascii_digit());
        line.role = if duplicates {
            Role::Skipped
        } else {
            Role::Written
        };
        Some(())
    }

    fn mark(&mut self) -> Option<String> {
        while self.peek().is_some_and(|next| matches!(next, ' ' | '\t')) {
            self.at += 1;
        }
        let mut mark = String::new();
        while let Some(next) = self.peek() {
            if next.is_whitespace() || matches!(next, ';' | '|' | '&' | '<' | '>' | '(' | ')') {
                break;
            }
            self.at += 1;
            match next {
                '\'' => mark.push_str(&self.quoted()?),
                '"' => self.double_quoted(&mut mark)?,
                '\\' => mark.push(self.take()?),
                letter => mark.push(letter),
            }
        }
        (!mark.is_empty()).then_some(mark)
    }

    fn skip_heredocs(&mut self) {
        for heredoc in mem::take(&mut self.heredocs) {
            let mut body = String::new();
            while self.at < self.text.len() {
                let line: String = self.text[self.at..]
                    .iter()
                    .take_while(|letter| **letter != '\n')
                    .collect();
                self.at = (self.at + line.chars().count() + 1).min(self.text.len());
                let line = if heredoc.indented {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if line == heredoc.mark {
                    break;
                }
                body.push_str(line);
                body.push('\n');
            }
            let waits = |step: &&mut Step| step.awaits.contains(&heredoc.number);
            if let Some(step) = self.steps.iter_mut().rev().find(waits) {
                step.awaits.retain(|number| *number != heredoc.number);
                step.given.push(body);
            }
        }
    }

    fn skip_comment(&mut self) {
        while self.peek().is_some_and(|next| next != '\n') {
            self.at += 1;
        }
    }

    fn skip_arithmetic(&mut self) -> Option<()> {
        let mut open = 2;
        while open > 0 {
            match self.take()? {
                '(' => open += 1,
                ')' => open -= 1,
                _ => {}
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests;
