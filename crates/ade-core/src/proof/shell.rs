use std::iter::Peekable;
use std::str::Chars;

const NOWHERE: [&str; 4] = ["/dev/null", "/dev/stdout", "/dev/stderr", "/dev/tty"];

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Step {
    pub(super) words: Vec<String>,
    pub(super) text: String,
    pub(super) writes: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Statement {
    pub(super) steps: Vec<Step>,
    pub(super) is_plain_chain: bool,
    pub(super) is_background: bool,
}

#[derive(Default)]
struct Word {
    text: String,
    value: String,
}

#[derive(Clone, Copy)]
enum Target {
    Read,
    Written,
    Copied,
}

impl Target {
    fn writes(self, name: &str) -> bool {
        match self {
            Target::Read => false,
            Target::Written => !NOWHERE.contains(&name),
            Target::Copied => {
                let number = name.strip_suffix('-').unwrap_or(name);
                !number.chars().all(|sign| sign.is_ascii_digit())
            }
        }
    }
}

struct Scanner<'a> {
    signs: Peekable<Chars<'a>>,
    word: Option<Word>,
    target: Option<Target>,
    step: Step,
    steps: Vec<Step>,
    is_mixed: bool,
    statements: Vec<Statement>,
}

pub(super) fn statements(command: &str) -> Option<Vec<Statement>> {
    let mut scanner = Scanner {
        signs: command.chars().peekable(),
        word: None,
        target: None,
        step: Step::default(),
        steps: Vec::new(),
        is_mixed: false,
        statements: Vec::new(),
    };
    while let Some(sign) = scanner.signs.next() {
        scanner.take(sign)?;
    }
    scanner.statement_ends(false)?;
    (!scanner.statements.is_empty()).then_some(scanner.statements)
}

impl Scanner<'_> {
    fn take(&mut self, sign: char) -> Option<()> {
        match sign {
            '`' | '(' | ')' => None,
            '$' if self.signs.peek() == Some(&'\'') => None,
            '\'' => self.single_quoted(),
            '"' => self.double_quoted(),
            '\\' => {
                let next = self.signs.next()?;
                if next != '\n' {
                    self.adds(&['\\', next], Some(next));
                }
                Some(())
            }
            '#' if self.word.is_none() => {
                while self.signs.next_if(|sign| *sign != '\n').is_some() {}
                Some(())
            }
            ' ' | '\t' | '\r' => {
                self.word_ends();
                Some(())
            }
            '\n' => self.line_ends(),
            ';' => self.statement_ends(false),
            '|' => {
                let _ = self.signs.next_if(|sign| matches!(sign, '|' | '&'));
                self.is_mixed = true;
                self.step_ends()
            }
            '&' if self.signs.next_if_eq(&'&').is_some() => self.step_ends(),
            '&' if self.signs.next_if_eq(&'>').is_some() => {
                self.word_ends();
                let _ = self.signs.next_if_eq(&'>');
                self.expects(Target::Written)
            }
            '&' => self.statement_ends(true),
            '<' | '>' => self.redirected(sign),
            _ => {
                self.adds(&[sign], Some(sign));
                Some(())
            }
        }
    }

    fn adds(&mut self, text: &[char], value: Option<char>) {
        let word = self.word.get_or_insert_default();
        word.text.extend(text);
        word.value.extend(value);
    }

    fn single_quoted(&mut self) -> Option<()> {
        self.adds(&['\''], None);
        loop {
            match self.signs.next()? {
                '\'' => break,
                sign => self.adds(&[sign], Some(sign)),
            }
        }
        self.adds(&['\''], None);
        Some(())
    }

    fn double_quoted(&mut self) -> Option<()> {
        self.adds(&['"'], None);
        loop {
            match self.signs.next()? {
                '"' => break,
                '`' => return None,
                '$' if self.signs.peek() == Some(&'(') => return None,
                '\\' => {
                    let next = self.signs.next()?;
                    if !matches!(next, '"' | '\\' | '$' | '`' | '\n') {
                        self.adds(&[], Some('\\'));
                    }
                    self.adds(&['\\', next], Some(next).filter(|sign| *sign != '\n'));
                }
                sign => self.adds(&[sign], Some(sign)),
            }
        }
        self.adds(&['"'], None);
        Some(())
    }

    fn redirected(&mut self, sign: char) -> Option<()> {
        let is_a_descriptor = self
            .word
            .as_ref()
            .is_some_and(|word| word.text.chars().all(|sign| sign.is_ascii_digit()));
        if is_a_descriptor {
            self.word = None;
        }
        self.word_ends();
        let next = self.signs.next_if(|next| {
            matches!(
                (sign, next),
                ('<', '<' | '>' | '&') | ('>', '>' | '|' | '&')
            )
        });
        self.expects(match (sign, next) {
            ('<', Some('<')) => return None,
            ('<', None | Some('&')) => Target::Read,
            ('>', Some('&')) => Target::Copied,
            _ => Target::Written,
        })
    }

    fn expects(&mut self, target: Target) -> Option<()> {
        self.target.replace(target).is_none().then_some(())
    }

    fn word_ends(&mut self) {
        let Some(word) = self.word.take() else {
            return;
        };
        if let Some(target) = self.target.take() {
            self.step.writes |= target.writes(&word.value);
            return;
        }
        if !self.step.text.is_empty() {
            self.step.text.push(' ');
        }
        self.step.text.push_str(&word.text);
        self.step.words.push(word.value);
    }

    fn has_no_step(&self) -> bool {
        self.step.words.is_empty() && !self.step.writes
    }

    fn step_ends(&mut self) -> Option<()> {
        self.word_ends();
        if self.target.is_some() || self.has_no_step() {
            return None;
        }
        self.steps.push(std::mem::take(&mut self.step));
        Some(())
    }

    fn line_ends(&mut self) -> Option<()> {
        self.word_ends();
        let goes_on = self.has_no_step() && self.target.is_none() && !self.steps.is_empty();
        if goes_on {
            return Some(());
        }
        self.statement_ends(false)
    }

    fn statement_ends(&mut self, is_background: bool) -> Option<()> {
        self.word_ends();
        if self.has_no_step() && self.target.is_none() && self.steps.is_empty() {
            return Some(());
        }
        self.step_ends()?;
        self.statements.push(Statement {
            steps: std::mem::take(&mut self.steps),
            is_plain_chain: !std::mem::take(&mut self.is_mixed),
            is_background,
        });
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(command: &str) -> Vec<Vec<String>> {
        let read = statements(command).unwrap_or_default();
        read.into_iter()
            .map(|statement| statement.steps.into_iter().map(|step| step.text).collect())
            .collect()
    }

    #[test]
    fn separators_count_only_outside_quotes() {
        for (command, wanted) in [
            ("a; b && c", vec![vec!["a"], vec!["b", "c"]]),
            ("a 'x; y' \"p && q\"", vec![vec!["a 'x; y' \"p && q\""]]),
            (r"a x\;y \| z", vec![vec![r"a x\;y \| z"]]),
            ("a &&\n b\nc", vec![vec!["a", "b"], vec!["c"]]),
            ("a \\\n  --long", vec![vec!["a --long"]]),
            ("a # b; it's\nc", vec![vec!["a"], vec!["c"]]),
            (
                "a 2>&1 | b >&2 & c &> /dev/null",
                vec![vec!["a", "b"], vec!["c"]],
            ),
            ("a;", vec![vec!["a"]]),
        ] {
            assert_eq!(texts(command), wanted, "{command}");
        }
    }

    #[test]
    fn what_cannot_be_read_is_not_guessed() {
        for command in [
            "",
            "a 'open",
            "a \"open",
            "a <<EOF\nb\nEOF",
            "a $(b; c)",
            "a \"$(b)\"",
            "a `b`",
            "(a; b)",
            "a &&",
            "a && ; b",
            "a >",
            "a \\",
        ] {
            assert_eq!(statements(command), None, "{command}");
        }
    }

    #[test]
    fn only_a_redirect_into_a_file_writes() {
        let writes = |command: &str| statements(command).unwrap()[0].steps[0].writes;
        for command in [
            "a > b", "a >>b", "a &>b", "a 2>b", "a >|b", "a >& b", "a <> b",
        ] {
            assert!(writes(command), "{command}");
        }
        for command in [
            "a 2>&1",
            "a >&2",
            "a 2>/dev/null",
            "a < b",
            "a '>' b",
            "a 2>&-",
        ] {
            assert!(!writes(command), "{command}");
        }
    }
}
