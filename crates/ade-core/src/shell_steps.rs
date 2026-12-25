mod heredoc;
mod redirects;

use std::mem;
use std::ops::Range;

use heredoc::Heredoc;

const DEEPEST: usize = 48;
const ENDS_A_BLOCK: [&str; 4] = ["}", "done", "fi", "esac"];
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Link {
    pub(crate) fed_by: Range<usize>,
    pub(crate) inside: Range<usize>,
    pub(crate) reads: Vec<String>,
}

pub fn steps(command: &str) -> Option<Vec<Step>> {
    linked(command).map(|(steps, _)| steps)
}

pub(crate) fn linked(command: &str) -> Option<(Vec<Step>, Vec<Link>)> {
    let mut scanner = Scanner {
        text: command.chars().collect(),
        at: 0,
        depth: 0,
        heredocs: Vec::new(),
        met: 0,
        steps: Vec::new(),
        links: Vec::new(),
        passed_in: 0..0,
    };
    scanner.list(None)?;
    Some((scanner.steps, scanner.links))
}

#[derive(Default)]
enum Role {
    #[default]
    Word,
    Skipped,
    Written,
    Given,
}

#[derive(Default)]
struct Line {
    step: Step,
    word: Option<String>,
    role: Role,
    testing: bool,
    link: Link,
    list_from: usize,
    from: usize,
    last: Range<usize>,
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
            Role::Skipped => self.link.reads.push(word),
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
    links: Vec<Link>,
    passed_in: Range<usize>,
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
            let link = Link {
                inside: line.from..self.steps.len(),
                ..mem::take(&mut line.link)
            };
            self.steps.push(step);
            self.links.push(link);
            line.last = line.from..self.steps.len();
        }
        line.from = self.steps.len();
    }

    fn pipe(&mut self, line: &mut Line) {
        self.finish(line);
        if self.eat('|') {
            return;
        }
        self.eat('&');
        let ends_a_block = self.steps.last().is_some_and(|step| {
            let first = step.words.first().map(String::as_str);
            first.is_some_and(|word| ENDS_A_BLOCK.contains(&word))
        });
        line.link.fed_by = match ends_a_block {
            true => line.list_from..self.steps.len(),
            false => line.last.clone(),
        };
    }

    fn group(&mut self, line: &mut Line) -> Option<()> {
        self.finish(line);
        self.passed_in = mem::take(&mut line.link.fed_by);
        self.nested(')')?;
        line.last = line.from..self.steps.len();
        line.from = self.steps.len();
        Some(())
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
        let from = self.steps.len();
        let mut line = Line {
            list_from: from,
            from,
            ..Line::default()
        };
        line.link.fed_by = mem::replace(&mut self.passed_in, 0..0);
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
                '|' => self.pipe(&mut line),
                ';' | ')' => self.finish(&mut line),
                '&' if self.eat('>') => {
                    line.close_word();
                    self.eat('>');
                    line.role = Role::Written;
                }
                '&' => self.finish(&mut line),
                '(' if line.word.is_none() && self.eat('(') => self.skip_arithmetic()?,
                '(' => self.group(&mut line)?,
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
                '\\' => text.push(match self.take()? {
                    'n' => '\n',
                    't' => '\t',
                    letter => letter,
                }),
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
