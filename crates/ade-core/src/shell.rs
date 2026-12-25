use std::iter::Peekable;
use std::str::Chars;

const WIDEST_HOME: usize = 7;
const NOWHERE: [&str; 4] = ["/dev/null", "/dev/stdout", "/dev/stderr", "/dev/tty"];

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) words: Vec<String>,
    pub(crate) text: String,
    pub(crate) writes: bool,
    pub(crate) into: Vec<String>,
    pub(crate) is_fed: bool,
    pub(crate) is_open: bool,
    pub(crate) empties: bool,
    pub(crate) adds: bool,
    pub(crate) reads_a_file: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Statement {
    pub(crate) steps: Vec<Step>,
    pub(crate) is_plain_chain: bool,
    pub(crate) is_background: bool,
}

#[derive(Default)]
struct Word {
    text: String,
    value: String,
    is_open: bool,
}

#[derive(Clone, Copy)]
enum Target {
    Read,
    Written,
    Added,
    Copied,
}

impl Target {
    fn writes(self, name: &str) -> bool {
        match self {
            Target::Read => false,
            Target::Written | Target::Added => !NOWHERE.contains(&name),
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
    is_fed: bool,
    opens_groups: bool,
    is_after_a_group: bool,
    statements: Vec<Statement>,
}

pub(crate) fn statements(command: &str) -> Option<Vec<Statement>> {
    read(command, false)
}

pub(crate) fn with_groups(command: &str) -> Option<Vec<Statement>> {
    read(command, true)
}

fn read(command: &str, opens_groups: bool) -> Option<Vec<Statement>> {
    let mut scanner = Scanner {
        signs: command.chars().peekable(),
        word: None,
        target: None,
        step: Step::default(),
        steps: Vec::new(),
        is_mixed: false,
        is_fed: false,
        opens_groups,
        is_after_a_group: false,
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
            '(' | ')' | '{' | '}' if self.opens_groups && self.is_a_group(sign) => {
                self.group_turns()
            }
            '`' | '(' | ')' => None,
            '$' if self.signs.peek() == Some(&'\'') => None,
            '$' => {
                self.expands();
                Some(())
            }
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
                let is_or = self.signs.next_if(|sign| matches!(sign, '|' | '&')) == Some('|');
                self.is_mixed = true;
                self.step_ends()?;
                self.is_fed = !is_or;
                Some(())
            }
            '&' if self.signs.next_if_eq(&'&').is_some() => self.step_ends(),
            '&' if self.signs.next_if_eq(&'>').is_some() => {
                self.word_ends();
                let adds = self.signs.next_if_eq(&'>').is_some();
                self.expects(if adds { Target::Added } else { Target::Written })
            }
            '&' => self.statement_ends(true),
            '<' | '>' => self.redirected(sign),
            _ => {
                self.adds(&[sign], Some(sign));
                Some(())
            }
        }
    }

    fn is_a_group(&mut self, sign: char) -> bool {
        let is_bare = self.word.is_none() && self.target.is_none();
        match sign {
            ')' => self.target.is_none(),
            '(' if !is_bare => {
                let is_plain = self.word.as_ref().is_some_and(|word| {
                    let mut signs = word.text.chars();
                    signs.all(|sign| sign.is_ascii_alphanumeric() || matches!(sign, '_' | '-'))
                });
                is_plain && self.signs.peek() == Some(&')')
            }
            '(' => true,
            _ => {
                let ends = self.signs.peek();
                is_bare && ends.is_none_or(|next| next.is_whitespace() || matches!(next, ';' | ')'))
            }
        }
    }

    fn group_turns(&mut self) -> Option<()> {
        self.word_ends();
        if !self.has_no_step() {
            self.step_ends()?;
        }
        self.is_after_a_group = true;
        Some(())
    }

    fn expands(&mut self) {
        let rest = self.signs.clone().take(WIDEST_HOME).collect::<String>();
        let starts_a_name = |sign: char| sign.is_alphanumeric() || "_{@*#?!-$".contains(sign);
        let after_a_place = ["HOME", "{HOME}", "PWD", "{PWD}"]
            .iter()
            .find_map(|home| rest.strip_prefix(home));
        let is_known = after_a_place.is_some_and(|after| {
            let next = after.chars().next();
            next.is_none_or(|next| !(next.is_alphanumeric() || next == '_'))
        });
        let is_open = rest.starts_with(starts_a_name) && !is_known;
        self.adds(&['$'], Some('$'));
        self.word.get_or_insert_default().is_open |= is_open;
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
                '$' => self.expands(),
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
            ('>', Some('>')) => Target::Added,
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
        self.step.is_open |= word.is_open;
        if let Some(target) = self.target.take() {
            self.step.reads_a_file |= matches!(target, Target::Read);
            if target.writes(&word.value) {
                self.step.empties |= matches!(target, Target::Written);
                self.step.adds |= matches!(target, Target::Added);
                self.step.writes = true;
                self.step.into.push(word.value);
            }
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
        let was_a_group = std::mem::take(&mut self.is_after_a_group);
        if self.target.is_none() && self.has_no_step() && was_a_group {
            return Some(());
        }
        if self.target.is_some() || self.has_no_step() {
            return None;
        }
        let mut step = std::mem::take(&mut self.step);
        step.is_fed = std::mem::take(&mut self.is_fed);
        self.steps.push(step);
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
        if self.steps.is_empty() {
            return Some(());
        }
        self.statements.push(Statement {
            steps: std::mem::take(&mut self.steps),
            is_plain_chain: !std::mem::take(&mut self.is_mixed),
            is_background,
        });
        Some(())
    }
}

#[cfg(test)]
mod tests;
